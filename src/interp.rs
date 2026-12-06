//! Runs behavior scripts against the world.

use std::collections::HashMap;

use hecs::{Entity, World};

use crate::components::*;
use crate::expr::{self, Env, Op, Value};
use crate::input::Input;
use crate::script::*;

/// Most statements one event may run, so a `while` that never ends can't freeze the page.
const MAX_STEPS: usize = 100_000;

/// What scripts share between frames, and what they say.
#[derive(Default)]
pub struct Runtime {
    pub globals: HashMap<String, Value>,
    pub time: f64,
    /// `log` output and errors, waiting to be shown.
    pub logs: Vec<String>,
    pub errors: Vec<String>,
    /// Objects that scripts asked to destroy.
    doomed: Vec<Entity>,
    random: Option<Box<dyn FnMut() -> f64>>,
}

impl Runtime {
    pub fn with_random(random: impl FnMut() -> f64 + 'static) -> Self {
        Self { random: Some(Box::new(random)), ..Self::default() }
    }

    /// Forgets everything (for a new scene).
    pub fn reset(&mut self) {
        self.globals.clear();
        self.time = 0.0;
        self.doomed.clear();
    }
}

/// Names are matched with spaces as underscores, so "Object 1" is written Object_1.
fn same_name(name: &str, written: &str) -> bool {
    name.replace(' ', "_") == written
}

/// Runs every object's Create event.
pub fn start(world: &mut World, rt: &mut Runtime, input: &Input) {
    for entity in with_behavior(world) {
        run(world, rt, input, entity, Event::Create, 0.0);
    }
    destroy_doomed(world, rt, input);
}

/// Runs every object's Update event.
pub fn update(world: &mut World, rt: &mut Runtime, input: &Input, dt: f64) {
    rt.time += dt;
    for entity in with_behavior(world) {
        run(world, rt, input, entity, Event::Update, dt);
    }
    destroy_doomed(world, rt, input);
}

fn with_behavior(world: &World) -> Vec<Entity> {
    world.query::<(Entity, &Behavior)>().iter().map(|(e, _)| e).collect()
}

/// Runs the Destroy event of objects scripts asked to destroy, then removes them.
fn destroy_doomed(world: &mut World, rt: &mut Runtime, input: &Input) {
    while let Some(entity) = rt.doomed.pop() {
        if !world.contains(entity) {
            continue;
        }
        run(world, rt, input, entity, Event::Destroy, 0.0);
        let _ = world.despawn(entity);
    }
}

fn run(world: &mut World, rt: &mut Runtime, input: &Input, me: Entity, event: Event, dt: f64) {
    let (statements, mut vars) = match world.get::<&mut Behavior>(me) {
        Ok(mut b) if !b.failed => (b.statements(event), std::mem::take(&mut b.vars)),
        _ => return,
    };

    let mut ctx = Ctx { world, rt, input, me, vars: &mut vars, dt, steps: 0 };
    let result = ctx.block(&statements);

    let name = world.get::<&Name>(me).map(|n| n.0.clone()).unwrap_or_default();
    if let Ok(mut b) = world.get::<&mut Behavior>(me) {
        b.vars = vars;
        if let Err(e) = result {
            b.failed = true;
            rt.errors.push(format!("{name} ({event:?}): {e}"));
        }
    }
}

struct Ctx<'a> {
    world: &'a mut World,
    rt: &'a mut Runtime,
    input: &'a Input,
    me: Entity,
    vars: &'a mut HashMap<String, Value>,
    dt: f64,
    steps: usize,
}

impl Ctx<'_> {
    fn block(&mut self, statements: &[Stmt]) -> Result<(), String> {
        for statement in statements {
            self.steps += 1;
            if self.steps > MAX_STEPS {
                return Err("ran for too long (is a while loop never ending?)".into());
            }
            self.statement(statement)?;
        }
        Ok(())
    }

    fn statement(&mut self, statement: &Stmt) -> Result<(), String> {
        match statement {
            Stmt::Set { target, op, value } => {
                let value = expr::eval(value, self)?;
                let value = match op {
                    SetOp::Set => value,
                    _ => {
                        let current = self.get(target)?;
                        let op = match op {
                            SetOp::Add => Op::Add,
                            SetOp::Sub => Op::Sub,
                            SetOp::Mul => Op::Mul,
                            _ => Op::Div,
                        };
                        expr::binary(op, current, value)?
                    }
                };
                self.set(target, value)
            }
            Stmt::If { conditions, then, otherwise } => {
                if self.all(conditions)? {
                    self.block(then)
                } else {
                    self.block(otherwise)
                }
            }
            Stmt::While { conditions, body } => {
                while self.all(conditions)? {
                    self.steps += 1;
                    self.block(body)?;
                    if self.steps > MAX_STEPS {
                        return Err("ran for too long (is a while loop never ending?)".into());
                    }
                }
                Ok(())
            }
            Stmt::For { variable, from, to, body } => {
                let from = expr::eval(from, self)?.num()?;
                let to = expr::eval(to, self)?.num()?;
                let mut i = from;
                while i <= to {
                    self.vars.insert(variable.clone(), Value::Num(i));
                    self.block(body)?;
                    i += 1.0;
                }
                Ok(())
            }
            Stmt::Call { target, component, function, args } => self.call(target, component, function, args),
            Stmt::Destroy { target } => {
                let entity = self.object(target)?;
                if !self.rt.doomed.contains(&entity) {
                    self.rt.doomed.push(entity);
                }
                Ok(())
            }
            Stmt::Log(message) => {
                let message = expr::eval(message, self)?;
                self.rt.logs.push(message.to_string());
                Ok(())
            }
        }
    }

    /// Runs a component function such as `body.move`: it changes one or more fields of `target`.
    fn call(&mut self, target: &str, component: &str, function: &str, args: &Args) -> Result<(), String> {
        let entity = self.object(target)?;
        let name = format!("{component}.{function}");
        let amount = |key: &str, this: &mut Self| -> Result<Value, String> {
            let expr = args.exprs.get(key).ok_or_else(|| format!("{name}: `{key}` is missing"))?;
            expr::eval(expr, this)
        };
        let word = |key: &str, default: &str| args.words.get(key).map_or(default, |w| w.as_str()).to_string();

        // Fields to change, and what to change them with
        let changes: Vec<(&str, Value)> = match (component, function) {
            ("position", "moveTo") => vec![("x", amount("x", self)?), ("y", amount("y", self)?)],
            ("body", "stop") => {
                for field in ["velocityX", "velocityY"] {
                    set_field(self.world, entity, "body", field, Value::Num(0.0))?;
                }
                return Ok(());
            }
            ("body", "jump") => {
                let (grounded, force) = {
                    let body = self.world.get::<&Body>(entity).map_err(|_| missing("body"))?;
                    (body.grounded, body.jump_force)
                };
                // Like KAPLAY's jump(), it only works from the ground
                if grounded {
                    set_field(self.world, entity, "body", "velocityY", Value::Num(-(force as f64)))?;
                }
                return Ok(());
            }
            ("text", "setText") => vec![("text", amount("text", self)?)],
            _ => {
                let fields: &[&str] = match (component, function) {
                    ("position", "move") => &["x", "y"],
                    ("body", "move") => &["velocityX", "velocityY"],
                    ("rectangle", "resize") => &["width", "height"],
                    ("circle", "resize") => &["radius"],
                    ("text", "resize") => &["size"],
                    ("outline", "resize") => &["width"],
                    ("scale", "scale") => &["x", "y"],
                    ("rotation", "rotate") => &["angle"],
                    ("opacity", "fade") => &["opacity"],
                    ("camera", "zoom") => &["zoom"],
                    _ => return Err(format!("`{component}` has no function `{function}`")),
                };
                let picked: Vec<&str> = match (fields.len(), word("axis", "both").as_str()) {
                    (1, _) | (_, "both") => fields.to_vec(),
                    (_, "x") | (_, "horizontal") => vec![fields[0]],
                    (_, "y") | (_, "vertical") => vec![fields[1]],
                    (_, other) => return Err(format!("{name}: unknown axis `{other}`")),
                };
                let amount = amount("amount", self)?;
                // A body's Move sets its velocity; it never builds on the old one
                let op = match if (component, function) == ("body", "move") { "set".to_string() } else { word("op", "add") }.as_str() {
                    "set" => None,
                    "add" => Some(Op::Add),
                    "sub" => Some(Op::Sub),
                    "mul" => Some(Op::Mul),
                    "div" => Some(Op::Div),
                    other => return Err(format!("{name}: unknown operation `{other}`")),
                };
                let mut changes = Vec::new();
                for field in picked {
                    let value = match op {
                        None => amount.clone(),
                        Some(op) => expr::binary(op, get_field(self.world, entity, component, field)?, amount.clone())?,
                    };
                    changes.push((field, value));
                }
                changes
            }
        };
        for (field, value) in changes {
            set_field(self.world, entity, component, field, value)?;
        }
        Ok(())
    }

    fn all(&mut self, conditions: &[Condition]) -> Result<bool, String> {
        for condition in conditions {
            if self.holds(&condition.check)? == condition.negate {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn holds(&mut self, check: &Check) -> Result<bool, String> {
        match check {
            Check::Key { key, state } => Ok(match state {
                KeyState::Down => self.input.down.contains(key),
                KeyState::Pressed => self.input.pressed.contains(key),
                KeyState::Released => self.input.released.contains(key),
            }),
            Check::Compare { left, op, right } => {
                let left = expr::eval(left, self)?;
                let right = expr::eval(right, self)?;
                let order = match (&left, &right) {
                    (Value::Num(a), Value::Num(b)) => a.partial_cmp(b),
                    (Value::Str(a), Value::Str(b)) => Some(a.cmp(b)),
                    // Text is never equal to a number
                    _ => {
                        return match op {
                            Compare::Eq => Ok(false),
                            Compare::Ne => Ok(true),
                            _ => Err(format!("can't compare {left} and {right}")),
                        };
                    }
                };
                let Some(order) = order else { return Ok(false) };
                Ok(match op {
                    Compare::Eq => order.is_eq(),
                    Compare::Ne => order.is_ne(),
                    Compare::Lt => order.is_lt(),
                    Compare::Gt => order.is_gt(),
                    Compare::Le => order.is_le(),
                    Compare::Ge => order.is_ge(),
                })
            }
        }
    }

    /// "self" or an object's name.
    fn object(&self, name: &str) -> Result<Entity, String> {
        if name == "self" {
            return Ok(self.me);
        }
        self.world
            .query::<(Entity, &Name)>()
            .iter()
            .find(|(_, n)| same_name(&n.0, name))
            .map(|(e, _)| e)
            .ok_or_else(|| format!("there's no object called `{name}`"))
    }

    fn set(&mut self, path: &[String], value: Value) -> Result<(), String> {
        match path {
            [name] => {
                self.vars.insert(name.clone(), value);
                Ok(())
            }
            [scope, name] if scope == "global" => {
                self.rt.globals.insert(name.clone(), value);
                Ok(())
            }
            [object, name] => {
                let entity = self.object(object)?;
                if entity == self.me {
                    self.vars.insert(name.clone(), value);
                    return Ok(());
                }
                let mut behavior = self
                    .world
                    .get::<&mut Behavior>(entity)
                    .map_err(|_| format!("`{object}` has no behavior, so it has no variables"))?;
                behavior.vars.insert(name.clone(), value);
                Ok(())
            }
            [object, component, field] => {
                let entity = self.object(object)?;
                set_field(self.world, entity, component, field, value)
            }
            _ => Err("can't change this".into()),
        }
    }
}

impl Env for Ctx<'_> {
    fn get(&mut self, path: &[String]) -> Result<Value, String> {
        match path {
            [name] => match name.as_str() {
                "PI" => Ok(Value::Num(std::f64::consts::PI)),
                "SW" => Ok(Value::Num(self.input.screen.0 as f64)),
                "SH" => Ok(Value::Num(self.input.screen.1 as f64)),
                "dt" => Ok(Value::Num(self.dt)),
                "time" => Ok(Value::Num(self.rt.time)),
                // A variable nobody set yet is 0
                _ => Ok(self.vars.get(name).cloned().unwrap_or(Value::Num(0.0))),
            },
            [scope, name] if scope == "global" => Ok(self.rt.globals.get(name).cloned().unwrap_or(Value::Num(0.0))),
            [scope, axis] if scope == "mouse" => match axis.as_str() {
                "x" => Ok(Value::Num(self.input.mouse.0 as f64)),
                "y" => Ok(Value::Num(self.input.mouse.1 as f64)),
                _ => Err("use mouse.x or mouse.y".into()),
            },
            [scope, name] if scope == "gamepad" => self
                .input
                .pad
                .get(name)
                .map(|v| Value::Num(v as f64))
                .ok_or_else(|| "use gamepad.leftX, leftY, rightX, rightY, leftTrigger or rightTrigger".to_string()),
            [object, name] => {
                let entity = self.object(object)?;
                if entity == self.me {
                    return Ok(self.vars.get(name).cloned().unwrap_or(Value::Num(0.0)));
                }
                let behavior = self
                    .world
                    .get::<&Behavior>(entity)
                    .map_err(|_| format!("`{object}` has no behavior, so it has no variables"))?;
                Ok(behavior.vars.get(name).cloned().unwrap_or(Value::Num(0.0)))
            }
            [object, component, field] => {
                let entity = self.object(object)?;
                get_field(self.world, entity, component, field)
            }
            _ => Err("can't read this".into()),
        }
    }

    fn random(&mut self) -> f64 {
        match self.rt.random.as_mut() {
            Some(random) => random(),
            None => 0.5,
        }
    }
}

fn missing(component: &str) -> String {
    format!("the object has no `{component}` component")
}

fn unknown(component: &str, field: &str) -> String {
    format!("`{component}` has no `{field}`")
}

fn flag(v: &Value) -> f64 {
    if v.truthy() { 1.0 } else { 0.0 }
}

pub fn get_field(world: &World, entity: Entity, component: &str, field: &str) -> Result<Value, String> {
    macro_rules! read {
        ($ty:ty, $get:expr) => {{
            let c = world.get::<&$ty>(entity).map_err(|_| missing(component))?;
            $get(&*c)
        }};
    }
    let n = |x: f32| Ok(Value::Num(x as f64));
    match (component, field) {
        ("position", "x") => read!(Position, |c: &Position| n(c.x)),
        ("position", "y") => read!(Position, |c: &Position| n(c.y)),
        ("rectangle", "width") => read!(Rectangle, |c: &Rectangle| n(c.width)),
        ("rectangle", "height") => read!(Rectangle, |c: &Rectangle| n(c.height)),
        ("circle", "radius") => read!(Circle, |c: &Circle| n(c.radius)),
        ("circle", "fill") => read!(Circle, |c: &Circle| Ok(Value::Num(c.fill as u8 as f64))),
        ("text", "text") => read!(Text, |c: &Text| Ok(Value::Str(c.text.clone()))),
        ("text", "size") => read!(Text, |c: &Text| n(c.size)),
        ("camera", "zoom") => read!(Camera, |c: &Camera| n(c.zoom)),
        ("outline", "width") => read!(Outline, |c: &Outline| n(c.width)),
        ("scale", "x") => read!(Scale, |c: &Scale| n(c.x)),
        ("scale", "y") => read!(Scale, |c: &Scale| n(c.y)),
        ("rotation", "angle") => read!(Rotation, |c: &Rotation| n(c.angle)),
        ("opacity", "opacity") => read!(Opacity, |c: &Opacity| n(c.opacity)),
        ("body", "isStatic") => read!(Body, |c: &Body| Ok(Value::Num(c.is_static as u8 as f64))),
        ("body", "gravityScale") => read!(Body, |c: &Body| n(c.gravity_scale)),
        ("body", "jumpForce") => read!(Body, |c: &Body| n(c.jump_force)),
        ("body", "grounded") => read!(Body, |c: &Body| Ok(Value::Num(c.grounded as u8 as f64))),
        ("body", "velocityX") => read!(Body, |c: &Body| n(c.velocity_x)),
        ("body", "velocityY") => read!(Body, |c: &Body| n(c.velocity_y)),
        _ => Err(unknown(component, field)),
    }
}

pub fn set_field(world: &mut World, entity: Entity, component: &str, field: &str, value: Value) -> Result<(), String> {
    macro_rules! write {
        ($ty:ty, $set:expr) => {{
            let mut c = world.get::<&mut $ty>(entity).map_err(|_| missing(component))?;
            $set(&mut *c)
        }};
    }
    let f = |v: &Value| v.num().map(|n| n as f32);
    match (component, field) {
        ("position", "x") => write!(Position, |c: &mut Position| f(&value).map(|n| c.x = n)),
        ("position", "y") => write!(Position, |c: &mut Position| f(&value).map(|n| c.y = n)),
        ("rectangle", "width") => write!(Rectangle, |c: &mut Rectangle| f(&value).map(|n| c.width = n)),
        ("rectangle", "height") => write!(Rectangle, |c: &mut Rectangle| f(&value).map(|n| c.height = n)),
        ("circle", "radius") => write!(Circle, |c: &mut Circle| f(&value).map(|n| c.radius = n)),
        ("circle", "fill") => write!(Circle, |c: &mut Circle| {
            c.fill = flag(&value) != 0.0;
            Ok(())
        }),
        ("text", "text") => write!(Text, |c: &mut Text| {
            c.text = value.to_string();
            Ok(())
        }),
        ("text", "size") => write!(Text, |c: &mut Text| f(&value).map(|n| c.size = n)),
        ("camera", "zoom") => write!(Camera, |c: &mut Camera| {
            let zoom = f(&value)?;
            if zoom <= 0.0 {
                return Err("camera zoom must be greater than 0".to_string());
            }
            c.zoom = zoom;
            Ok(())
        }),
        ("outline", "width") => write!(Outline, |c: &mut Outline| f(&value).map(|n| c.width = n)),
        ("scale", "x") => write!(Scale, |c: &mut Scale| f(&value).map(|n| c.x = n)),
        ("scale", "y") => write!(Scale, |c: &mut Scale| f(&value).map(|n| c.y = n)),
        ("rotation", "angle") => write!(Rotation, |c: &mut Rotation| f(&value).map(|n| c.angle = n)),
        ("opacity", "opacity") => write!(Opacity, |c: &mut Opacity| f(&value).map(|n| c.opacity = n.clamp(0.0, 1.0))),
        ("body", "velocityX") => write!(Body, |c: &mut Body| f(&value).map(|n| c.velocity_x = n)),
        ("body", "velocityY") => write!(Body, |c: &mut Body| f(&value).map(|n| c.velocity_y = n)),
        ("body", "isStatic") => Err("a body can't change between static and dynamic while running".into()),
        ("body", "gravityScale") => write!(Body, |c: &mut Body| f(&value).map(|n| c.gravity_scale = n)),
        ("body", "jumpForce") => write!(Body, |c: &mut Body| f(&value).map(|n| c.jump_force = n)),
        ("body", "grounded") => Err("`grounded` is set by physics; use jump to leave the ground".into()),
        _ => Err(unknown(component, field)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hecs::EntityBuilder;

    fn ex(src: &str) -> expr::Expr {
        expr::parse(src).unwrap()
    }

    fn set(target: &str, op: SetOp, value: &str) -> Stmt {
        Stmt::Set { target: expr::parse_reference(target).unwrap(), op, value: ex(value) }
    }

    fn compare(left: &str, op: Compare, right: &str) -> Vec<Condition> {
        vec![Condition { negate: false, check: Check::Compare { left: ex(left), op, right: ex(right) } }]
    }

    fn key(key: &str, state: KeyState) -> Vec<Condition> {
        vec![Condition { negate: false, check: Check::Key { key: key.into(), state } }]
    }

    fn object(world: &mut World, name: &str, x: f32, behavior: Option<Behavior>) -> Entity {
        let mut e = EntityBuilder::new();
        e.add(Name(name.into()));
        e.add(Position { x, y: 0.0 });
        if let Some(b) = behavior {
            e.add(b);
        }
        world.spawn(e.build())
    }

    fn x(world: &World, e: Entity) -> f32 {
        world.get::<&Position>(e).unwrap().x
    }

    fn var(world: &World, e: Entity, name: &str) -> Value {
        world.get::<&Behavior>(e).unwrap().vars[name].clone()
    }

    fn setup(update: Vec<Stmt>) -> (World, Entity) {
        let mut world = World::new();
        let e = object(&mut world, "Player", 0.0, Some(Behavior::from_events(vec![], update, vec![])));
        (world, e)
    }

    #[test]
    fn create_runs_once_and_update_every_frame() {
        let mut world = World::new();
        let behavior = Behavior::from_events(
            vec![set("n", SetOp::Set, "10")],
            vec![set("n", SetOp::Add, "1"), set("self.position.x", SetOp::Set, "n * 2")],
            vec![],
        );
        let e = object(&mut world, "Player", 0.0, Some(behavior));
        let (mut rt, input) = (Runtime::default(), Input::default());
        start(&mut world, &mut rt, &input);
        assert_eq!(var(&world, e, "n"), Value::Num(10.0));
        update(&mut world, &mut rt, &input, 0.016);
        update(&mut world, &mut rt, &input, 0.016);
        assert_eq!(var(&world, e, "n"), Value::Num(12.0));
        assert_eq!(x(&world, e), 24.0);
    }

    #[test]
    fn if_else_and_comparisons() {
        let branch = Stmt::If {
            conditions: compare("n", Compare::Ge, "3"),
            then: vec![set("self.position.x", SetOp::Set, "100")],
            otherwise: vec![set("self.position.x", SetOp::Set, "-100")],
        };
        let (mut world, e) = setup(vec![set("n", SetOp::Add, "1"), branch]);
        let (mut rt, input) = (Runtime::default(), Input::default());
        update(&mut world, &mut rt, &input, 0.0);
        assert_eq!(x(&world, e), -100.0);
        update(&mut world, &mut rt, &input, 0.0);
        update(&mut world, &mut rt, &input, 0.0);
        assert_eq!(x(&world, e), 100.0);
    }

    #[test]
    fn while_and_for_loops() {
        let (mut world, e) = setup(vec![
            Stmt::While { conditions: compare("a", Compare::Lt, "5"), body: vec![set("a", SetOp::Add, "1")] },
            Stmt::For {
                variable: "i".into(),
                from: ex("1"),
                to: ex("4"),
                body: vec![set("sum", SetOp::Add, "i")],
            },
        ]);
        let (mut rt, input) = (Runtime::default(), Input::default());
        update(&mut world, &mut rt, &input, 0.0);
        assert_eq!(var(&world, e, "a"), Value::Num(5.0));
        assert_eq!(var(&world, e, "sum"), Value::Num(10.0));
    }

    #[test]
    fn a_loop_that_never_ends_is_stopped_and_reported_once() {
        let (mut world, e) = setup(vec![Stmt::While { conditions: compare("1", Compare::Eq, "1"), body: vec![] }]);
        let (mut rt, input) = (Runtime::default(), Input::default());
        update(&mut world, &mut rt, &input, 0.0);
        update(&mut world, &mut rt, &input, 0.0);
        assert_eq!(rt.errors.len(), 1);
        assert!(rt.errors[0].contains("too long"));
        assert!(world.get::<&Behavior>(e).unwrap().failed);
    }

    #[test]
    fn checks_keys_pressed_down_and_released() {
        let (mut world, e) = setup(vec![
            Stmt::If { conditions: key("ArrowRight", KeyState::Down), then: vec![set("self.position.x", SetOp::Add, "5")], otherwise: vec![] },
            Stmt::If { conditions: key("Space", KeyState::Pressed), then: vec![set("jumps", SetOp::Add, "1")], otherwise: vec![] },
            Stmt::If {
                conditions: vec![Condition { negate: true, check: Check::Key { key: "a".into(), state: KeyState::Down } }],
                then: vec![set("not_a", SetOp::Add, "1")],
                otherwise: vec![],
            },
        ]);
        let (mut rt, mut input) = (Runtime::default(), Input::default());
        input.press("ArrowRight".into());
        input.press("Space".into());
        update(&mut world, &mut rt, &input, 0.0);
        input.end_frame();
        update(&mut world, &mut rt, &input, 0.0);
        assert_eq!(x(&world, e), 10.0);
        assert_eq!(var(&world, e, "jumps"), Value::Num(1.0));
        assert_eq!(var(&world, e, "not_a"), Value::Num(2.0));
    }

    #[test]
    fn modifies_other_objects_and_their_variables() {
        let mut world = World::new();
        let other_behavior = Behavior::from_events(vec![set("hp", SetOp::Set, "3")], vec![], vec![]);
        let other = object(&mut world, "Enemy 1", 50.0, Some(other_behavior));
        let player = object(
            &mut world,
            "Player",
            0.0,
            Some(Behavior::from_events(
                vec![],
                vec![set("Enemy_1.position.x", SetOp::Add, "1"), set("Enemy_1.hp", SetOp::Sub, "1"), set("copy", SetOp::Set, "Enemy_1.hp")],
                vec![],
            )),
        );
        let (mut rt, input) = (Runtime::default(), Input::default());
        start(&mut world, &mut rt, &input);
        update(&mut world, &mut rt, &input, 0.0);
        assert_eq!(x(&world, other), 51.0);
        assert_eq!(var(&world, other, "hp"), Value::Num(2.0));
        assert_eq!(var(&world, player, "copy"), Value::Num(2.0));
    }

    #[test]
    fn global_variables_are_shared() {
        let mut world = World::new();
        object(&mut world, "A", 0.0, Some(Behavior::from_events(vec![], vec![set("global.score", SetOp::Add, "1")], vec![])));
        let b = object(&mut world, "B", 0.0, Some(Behavior::from_events(vec![], vec![set("seen", SetOp::Set, "global.score")], vec![])));
        let (mut rt, input) = (Runtime::default(), Input::default());
        update(&mut world, &mut rt, &input, 0.0);
        assert_eq!(var(&world, b, "seen"), Value::Num(1.0));
    }

    #[test]
    fn destroy_runs_the_destroy_event_then_removes_the_object() {
        let mut world = World::new();
        let victim_behavior = Behavior::from_events(vec![], vec![], vec![set("global.deaths", SetOp::Add, "1")]);
        let victim = object(&mut world, "Victim", 0.0, Some(victim_behavior));
        object(
            &mut world,
            "Killer",
            0.0,
            Some(Behavior::from_events(vec![], vec![Stmt::Destroy { target: "Victim".into() }], vec![])),
        );
        let (mut rt, input) = (Runtime::default(), Input::default());
        update(&mut world, &mut rt, &input, 0.0);
        assert!(!world.contains(victim));
        assert_eq!(rt.globals["deaths"], Value::Num(1.0));
        update(&mut world, &mut rt, &input, 0.0); // the Victim is gone; the Killer now errors
        assert_eq!(rt.errors.len(), 1);
    }

    #[test]
    fn sets_text_and_reads_input_values() {
        let mut world = World::new();
        let mut e = EntityBuilder::new();
        e.add(Name("Label".into()));
        e.add(Text { text: "".into(), size: 20.0 });
        e.add(Behavior::from_events(
            vec![],
            vec![set("self.text.text", SetOp::Set, "\"x=\" + mouse.x + \" w=\" + SW")],
            vec![],
        ));
        let label = world.spawn(e.build());
        let (mut rt, mut input) = (Runtime::default(), Input::default());
        input.mouse = (12.0, 3.0);
        input.screen = (800.0, 600.0);
        update(&mut world, &mut rt, &input, 0.0);
        assert_eq!(world.get::<&Text>(label).unwrap().text, "x=12 w=800");
    }

    #[test]
    fn mistakes_are_reported_with_the_object_name() {
        let (mut world, _) = setup(vec![set("self.rectangle.width", SetOp::Set, "5")]);
        let (mut rt, input) = (Runtime::default(), Input::default());
        update(&mut world, &mut rt, &input, 0.0);
        assert!(rt.errors[0].starts_with("Player (Update)"), "{:?}", rt.errors);
        assert!(rt.errors[0].contains("no `rectangle`"));
    }

    fn call(component: &str, function: &str, words: &[(&str, &str)], exprs: &[(&str, &str)]) -> Stmt {
        let mut args = Args::default();
        for (k, v) in words {
            args.words.insert(k.to_string(), v.to_string());
        }
        for (k, v) in exprs {
            args.exprs.insert(k.to_string(), ex(v));
        }
        Stmt::Call { target: "self".into(), component: component.into(), function: function.into(), args }
    }

    #[test]
    fn component_functions_change_fields() {
        let mut world = World::new();
        let mut e = EntityBuilder::new();
        e.add(Name("A".into()));
        e.add(Position { x: 10.0, y: 10.0 });
        e.add(Body { velocity_x: 4.0, velocity_y: 4.0, ..Body::default() });
        e.add(Opacity { opacity: 1.0 });
        e.add(Behavior::from_events(
            vec![],
            vec![
                call("position", "move", &[("axis", "x"), ("op", "add")], &[("amount", "5")]),
                call("body", "move", &[("axis", "both")], &[("amount", "3")]),
                call("body", "move", &[("axis", "y"), ("op", "add")], &[("amount", "2")]),
                call("opacity", "fade", &[("op", "set")], &[("amount", "0.25")]),
                call("position", "moveTo", &[], &[("x", "1"), ("y", "2")]),
            ],
            vec![],
        ));
        let entity = world.spawn(e.build());
        let mut rt = Runtime::default();
        update(&mut world, &mut rt, &Input::default(), 0.016);
        assert!(rt.errors.is_empty(), "{:?}", rt.errors);
        let get = |c: &str, f: &str| get_field(&world, entity, c, f).unwrap().num().unwrap();
        assert_eq!((get("position", "x"), get("position", "y")), (1.0, 2.0));
        assert_eq!((get("body", "velocityX"), get("body", "velocityY")), (3.0, 2.0));
        assert_eq!(get("opacity", "opacity"), 0.25);

        let mut world = World::new();
        let mut e = EntityBuilder::new();
        e.add(Name("B".into()));
        e.add(Behavior::from_events(vec![], vec![call("body", "move", &[("op", "add")], &[("amount", "1")])], vec![]));
        world.spawn(e.build());
        update(&mut world, &mut rt, &Input::default(), 0.016);
        assert!(rt.errors.iter().any(|e| e.contains("no `body` component")), "{:?}", rt.errors);
    }

    #[test]
    fn jumping_only_works_from_the_ground() {
        let mut world = World::new();
        let mut spawn = |grounded: bool| {
            let mut e = EntityBuilder::new();
            e.add(Name("A".into()));
            e.add(Body { grounded, jump_force: 500.0, ..Body::default() });
            e.add(Behavior::from_events(vec![], vec![call("body", "jump", &[], &[])], vec![]));
            world.spawn(e.build())
        };
        let (on_ground, in_air) = (spawn(true), spawn(false));
        let mut rt = Runtime::default();
        update(&mut world, &mut rt, &Input::default(), 0.016);
        assert!(rt.errors.is_empty(), "{:?}", rt.errors);
        assert_eq!(get_field(&world, on_ground, "body", "velocityY").unwrap().num().unwrap(), -500.0);
        assert_eq!(get_field(&world, in_air, "body", "velocityY").unwrap().num().unwrap(), 0.0);
    }

    #[test]
    fn scripts_read_the_gamepad() {
        let mut world = World::new();
        let entity = setup_gamepad(&mut world);
        let mut rt = Runtime::default();
        let mut input = Input::default();
        input.update_gamepad(Some(&crate::input::PadFrame {
            buttons: [vec![true], vec![false; 16]].concat(),
            values: vec![0.0; 17],
            axes: vec![0.5, 0.0],
        }));
        update(&mut world, &mut rt, &input, 0.016);
        assert!(rt.errors.is_empty(), "{:?}", rt.errors);
        assert_eq!(get_field(&world, entity, "position", "x").unwrap().num().unwrap(), 150.0, "stick, then button A");
    }

    fn setup_gamepad(world: &mut World) -> Entity {
        let pad = |button: &str| Condition { negate: false, check: Check::Key { key: crate::input::pad_key(button).unwrap(), state: KeyState::Down } };
        let mut e = EntityBuilder::new();
        e.add(Name("A".into()));
        e.add(Position { x: 0.0, y: 0.0 });
        e.add(Behavior::from_events(
            vec![],
            vec![
                set("self.position.x", SetOp::Set, "gamepad.leftX * 100"),
                Stmt::If { conditions: vec![pad("a")], then: vec![set("self.position.x", SetOp::Add, "100")], otherwise: vec![] },
                Stmt::If { conditions: vec![pad("b")], then: vec![set("self.position.x", SetOp::Set, "-1")], otherwise: vec![] },
            ],
            vec![],
        ));
        world.spawn(e.build())
    }
}
