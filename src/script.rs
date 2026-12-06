//! The data of a `behavior` component: lifecycle events made of statements.
//!
//! ```js
//! { type: "behavior", data: { events: [
//!   { type: "create", actions: [ { type: "set", target: "score", op: "=", value: "0" } ] },
//!   { type: "update", actions: [
//!     { type: "if",
//!       conditions: [ { type: "key", key: "ArrowRight", state: "down" } ],
//!       then: [ { type: "set", target: "self.position.x", op: "+=", value: "200 * dt" } ],
//!       else: [] },
//!   ] },
//! ]}}
//! ```
//!
//! Statements: `set` (target, op `= += -= *= /=`, value), `if` (conditions, then, else),
//! `while` (conditions, body), `for` (variable, from, to, body), `destroy` (target),
//! `log` (message) and `call` (target, component, function, args: a component function such as
//! `body.move` with `{ axis, op, amount }`). Conditions are `compare` (left, op, right), `key`
//! (key, state `down|pressed|released`), `mouse` (button, state) and `gamepad` (button, state;
//! the buttons are `a b x y lb rb lt rt back start leftstick rightstick up down left right`). Each
//! condition can have `negate: true`, and a list of conditions must all hold.

use std::collections::HashMap;
use std::sync::Arc;

use js_sys::{Array, Object, Reflect};
use wasm_bindgen::prelude::*;

use crate::expr::{self, Expr, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SetOp {
    Set,
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Compare {
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyState {
    Down,
    Pressed,
    Released,
}

#[derive(Clone, Debug)]
pub enum Check {
    Compare { left: Expr, op: Compare, right: Expr },
    /// A key name, or "mouse0" / "mouse1" / "mouse2" for the mouse buttons.
    Key { key: String, state: KeyState },
}

#[derive(Clone, Debug)]
pub struct Condition {
    pub negate: bool,
    pub check: Check,
}

/// What a component function is given: plain words (`axis`, `op`) and calculations.
#[derive(Clone, Debug, Default)]
pub struct Args {
    pub words: HashMap<String, String>,
    pub exprs: HashMap<String, Expr>,
}

#[derive(Clone, Debug)]
pub enum Stmt {
    Set { target: Vec<String>, op: SetOp, value: Expr },
    If { conditions: Vec<Condition>, then: Vec<Stmt>, otherwise: Vec<Stmt> },
    While { conditions: Vec<Condition>, body: Vec<Stmt> },
    For { variable: String, from: Expr, to: Expr, body: Vec<Stmt> },
    /// A function of one of an object's components, e.g. `body.move`.
    Call { target: String, component: String, function: String, args: Args },
    /// "self" or the name of an object.
    Destroy { target: String },
    Log(Expr),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Create,
    Update,
    Destroy,
}

/// The behavior component. `vars` are this object's variables.
#[derive(Clone, Debug, Default)]
pub struct Behavior {
    pub create: Arc<Vec<Stmt>>,
    pub update: Arc<Vec<Stmt>>,
    pub destroy: Arc<Vec<Stmt>>,
    pub vars: HashMap<String, Value>,
    /// Set after a script error, so one mistake doesn't repeat 60 times a second.
    pub failed: bool,
}

impl Behavior {
    pub fn from_events(create: Vec<Stmt>, update: Vec<Stmt>, destroy: Vec<Stmt>) -> Self {
        Self { create: Arc::new(create), update: Arc::new(update), destroy: Arc::new(destroy), ..Self::default() }
    }

    pub fn statements(&self, event: Event) -> Arc<Vec<Stmt>> {
        match event {
            Event::Create => self.create.clone(),
            Event::Update => self.update.clone(),
            Event::Destroy => self.destroy.clone(),
        }
    }
}

// ---- reading it from JS

fn field(target: &JsValue, key: &str) -> Option<JsValue> {
    Reflect::get(target, &key.into()).ok().filter(|v| !v.is_undefined() && !v.is_null())
}

fn text(target: &JsValue, key: &str) -> Result<String, String> {
    field(target, key)
        .and_then(|v| v.as_string())
        .ok_or_else(|| format!("`{key}` is missing or isn't text"))
}

fn list(target: &JsValue, key: &str) -> Result<Vec<JsValue>, String> {
    match field(target, key) {
        None => Ok(Vec::new()),
        Some(v) => v.dyn_into::<Array>().map(|a| a.iter().collect()).map_err(|_| format!("`{key}` must be an array")),
    }
}

fn expression(target: &JsValue, key: &str) -> Result<Expr, String> {
    let value = field(target, key).ok_or_else(|| format!("`{key}` is missing"))?;
    if let Some(n) = value.as_f64() {
        return Ok(Expr::Num(n));
    }
    let src = value.as_string().ok_or_else(|| format!("`{key}` must be text or a number"))?;
    expr::parse(&src).map_err(|e| format!("`{src}`: {e}"))
}

fn state(target: &JsValue) -> Result<KeyState, String> {
    match text(target, "state")?.as_str() {
        "down" => Ok(KeyState::Down),
        "pressed" => Ok(KeyState::Pressed),
        "released" => Ok(KeyState::Released),
        other => Err(format!("unknown state `{other}`")),
    }
}

fn condition(c: &JsValue) -> Result<Condition, String> {
    let negate = field(c, "negate").and_then(|v| v.as_bool()).unwrap_or(false);
    let check = match text(c, "type")?.as_str() {
        "compare" => {
            let op = match text(c, "op")?.as_str() {
                "==" => Compare::Eq,
                "!=" => Compare::Ne,
                "<" => Compare::Lt,
                ">" => Compare::Gt,
                "<=" => Compare::Le,
                ">=" => Compare::Ge,
                other => return Err(format!("unknown comparison `{other}`")),
            };
            Check::Compare { left: expression(c, "left")?, op, right: expression(c, "right")? }
        }
        "key" => Check::Key { key: crate::input::normalize_key(&text(c, "key")?), state: state(c)? },
        "mouse" => {
            let button = text(c, "button")?;
            let key = crate::input::mouse_key(&button).ok_or_else(|| format!("unknown mouse button `{button}`"))?;
            Check::Key { key: key.to_string(), state: state(c)? }
        }
        "gamepad" => {
            let button = text(c, "button")?;
            let key = crate::input::pad_key(&button).ok_or_else(|| format!("unknown gamepad button `{button}`"))?;
            Check::Key { key, state: state(c)? }
        }
        other => return Err(format!("unknown condition `{other}`")),
    };
    Ok(Condition { negate, check })
}

fn conditions(s: &JsValue) -> Result<Vec<Condition>, String> {
    list(s, "conditions")?.iter().map(condition).collect()
}

fn statements(s: &JsValue, key: &str) -> Result<Vec<Stmt>, String> {
    list(s, key)?.iter().map(statement).collect()
}

fn statement(s: &JsValue) -> Result<Stmt, String> {
    let kind = text(s, "type")?;
    let wrap = |e: String| format!("{kind}: {e}");
    Ok(match kind.as_str() {
        "set" => {
            let op = match text(s, "op").unwrap_or_else(|_| "=".into()).as_str() {
                "=" => SetOp::Set,
                "+=" => SetOp::Add,
                "-=" => SetOp::Sub,
                "*=" => SetOp::Mul,
                "/=" => SetOp::Div,
                other => return Err(format!("set: unknown operation `{other}`")),
            };
            let target = text(s, "target").map_err(wrap)?;
            Stmt::Set {
                target: expr::parse_reference(&target).map_err(|e| format!("set: {e}"))?,
                op,
                value: expression(s, "value").map_err(|e| format!("set {target}: {e}"))?,
            }
        }
        "if" => Stmt::If {
            conditions: conditions(s).map_err(wrap)?,
            then: statements(s, "then")?,
            otherwise: statements(s, "else")?,
        },
        "while" => Stmt::While { conditions: conditions(s).map_err(wrap)?, body: statements(s, "body")? },
        "for" => Stmt::For {
            variable: text(s, "variable").map_err(wrap)?,
            from: expression(s, "from").map_err(wrap)?,
            to: expression(s, "to").map_err(wrap)?,
            body: statements(s, "body")?,
        },
        "call" => {
            let (component, function) = (text(s, "component").map_err(wrap)?, text(s, "function").map_err(wrap)?);
            let mut args = Args::default();
            if let Some(given) = field(s, "args") {
                let keys = Object::keys(&given.dyn_into::<Object>().map_err(|_| wrap("`args` must be an object".into()))?);
                for key in keys.iter().filter_map(|k| k.as_string()) {
                    if key == "axis" || key == "op" {
                        args.words.insert(key.clone(), text(&field(s, "args").unwrap(), &key).map_err(wrap)?);
                    } else {
                        let e = expression(&field(s, "args").unwrap(), &key).map_err(|e| format!("{component}.{function}: {e}"))?;
                        args.exprs.insert(key, e);
                    }
                }
            }
            Stmt::Call {
                target: text(s, "target").unwrap_or_else(|_| "self".into()),
                component,
                function,
                args,
            }
        }
        "destroy" => Stmt::Destroy { target: text(s, "target").unwrap_or_else(|_| "self".into()) },
        "log" => Stmt::Log(expression(s, "message").map_err(wrap)?),
        other => return Err(format!("unknown action `{other}`")),
    })
}

/// Reads the `data` of a behavior component.
pub fn parse(data: &JsValue) -> Result<Behavior, String> {
    let (mut create, mut update, mut destroy) = (Vec::new(), Vec::new(), Vec::new());
    for event in list(data, "events")? {
        let body = statements(&event, "actions")?;
        match text(&event, "type")?.as_str() {
            "create" => create.extend(body),
            "update" => update.extend(body),
            "destroy" => destroy.extend(body),
            other => return Err(format!("unknown event `{other}`")),
        }
    }
    Ok(Behavior::from_events(create, update, destroy))
}
