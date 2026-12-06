//! Physics for the `body` and `area` components, in the style of KAPLAY's `body()`.
//!
//! - A `body` that isn't static is pulled down by gravity and moves at its velocity
//!   (pixels per second). Nothing slows it down: no friction, no bounce, no turning.
//! - An object is solid when it has both a `body` and an `area`. A moving body that is
//!   solid is pushed out of every other solid object, and loses the part of its velocity
//!   that was heading into it. Standing on something sets `grounded`, which is what lets
//!   a body jump. A body without an area collides with nothing and falls through
//!   everything; an area without a body is not solid.
//! - Shapes are boxes (rectangle, text) and circles. Rotation does not affect them.
//! - A script that moves a body by changing its position or velocity takes effect at once:
//!   the components are the only state.

use glam::Vec2;
use hecs::{Entity, World};

use crate::components::*;

/// Gravity in pixels per second squared, pointing down the screen.
pub const GRAVITY: f32 = 1600.0;
const TIME_STEP: f32 = 1.0 / 60.0;
/// Frames longer than this are treated as this long, so a backgrounded tab
/// doesn't trigger a burst of catch-up steps.
const MAX_FRAME_TIME: f32 = 0.25;
/// A body moves in pieces no longer than this, so it can't jump over thin objects.
const MAX_PIECE: f32 = 8.0;
const MAX_PIECES: usize = 16;
/// How many times to push a body out of what it overlaps, per piece.
const PASSES: usize = 4;

#[derive(Default)]
struct Clock {
    accumulator: f32,
}

thread_local! {
    static CLOCK: std::cell::RefCell<Clock> = std::cell::RefCell::new(Clock::default());
}

/// Advances the simulation by `dt` seconds.
pub fn step(scene: &mut World, dt: f32) {
    let steps = CLOCK.with(|c| {
        let mut clock = c.borrow_mut();
        clock.accumulator += dt.clamp(0.0, MAX_FRAME_TIME);
        let mut steps = 0;
        while clock.accumulator >= TIME_STEP {
            clock.accumulator -= TIME_STEP;
            steps += 1;
        }
        steps
    });
    for _ in 0..steps {
        advance(scene, TIME_STEP);
    }
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Rect { center: Vec2, half: Vec2 },
    Circle { center: Vec2, radius: f32 },
}

impl Shape {
    fn center(&self) -> Vec2 {
        match *self {
            Self::Rect { center, .. } | Self::Circle { center, .. } => center,
        }
    }

    fn moved(self, by: Vec2) -> Self {
        match self {
            Self::Rect { center, half } => Self::Rect { center: center + by, half },
            Self::Circle { center, radius } => Self::Circle { center: center + by, radius },
        }
    }
}

/// The object's shape in the world, if it has one.
fn shape_of(
    position: &Position,
    anchor: Option<&Anchor>,
    scale: Option<&Scale>,
    rect: Option<&Rectangle>,
    circle: Option<&Circle>,
    text: Option<&Text>,
) -> Option<Shape> {
    let scale = scale.map_or(Vec2::ONE, |s| Vec2::new(s.x, s.y)).abs();
    let (size, is_circle) = if let Some(r) = rect {
        (Vec2::new(r.width, r.height), false)
    } else if let Some(c) = circle {
        (Vec2::splat(c.radius * 2.0), true)
    } else if let Some(t) = text.filter(|t| !t.text.is_empty()) {
        // The real size comes from the browser's font metrics, which physics
        // can't see, so this is an approximation.
        (Vec2::new(t.text.chars().count() as f32 * t.size * 0.55, t.size * 1.3), false)
    } else {
        return None;
    };
    let size = size * scale;
    // The shape's center relative to the position, which is where the anchor sits
    let center = Vec2::new(position.x, position.y) + (Vec2::splat(0.5) - anchor.copied().unwrap_or_default().factor()) * size;
    Some(if is_circle {
        Shape::Circle { center, radius: (size / 2.0).max_element() }
    } else {
        Shape::Rect { center, half: size / 2.0 }
    })
}

/// How far `a` overlaps `b`: the direction to push `a` out (away from `b`) and how far.
fn separation(a: &Shape, b: &Shape) -> Option<(Vec2, f32)> {
    match (*a, *b) {
        (Shape::Rect { center: ca, half: ha }, Shape::Rect { center: cb, half: hb }) => {
            let d = ca - cb;
            let overlap = ha + hb - d.abs();
            if overlap.x <= 0.0 || overlap.y <= 0.0 {
                return None;
            }
            // Leave along the way that takes the least movement
            Some(if overlap.x < overlap.y {
                (Vec2::new(if d.x >= 0.0 { 1.0 } else { -1.0 }, 0.0), overlap.x)
            } else {
                (Vec2::new(0.0, if d.y > 0.0 { 1.0 } else { -1.0 }), overlap.y)
            })
        }
        (Shape::Circle { center: ca, radius: ra }, Shape::Circle { center: cb, radius: rb }) => {
            let d = ca - cb;
            let distance = d.length();
            if distance >= ra + rb {
                return None;
            }
            let normal = if distance > 1e-6 { d / distance } else { Vec2::NEG_Y };
            Some((normal, ra + rb - distance))
        }
        (Shape::Circle { center, radius }, Shape::Rect { center: rc, half }) => circle_in_rect(center, radius, rc, half),
        (Shape::Rect { center: rc, half }, Shape::Circle { center, radius }) => {
            circle_in_rect(center, radius, rc, half).map(|(normal, depth)| (-normal, depth))
        }
    }
}

/// Pushes a circle out of a box: the direction from the box to the circle, and how far.
fn circle_in_rect(center: Vec2, radius: f32, rect_center: Vec2, half: Vec2) -> Option<(Vec2, f32)> {
    let d = center - rect_center;
    let diff = d - d.clamp(-half, half);
    let distance = diff.length();
    if distance > 1e-6 {
        return (distance < radius).then(|| (diff / distance, radius - distance));
    }
    // The circle's center is inside the box: leave through the nearest side
    let room = half - d.abs();
    Some(if room.x < room.y {
        (Vec2::new(if d.x >= 0.0 { 1.0 } else { -1.0 }, 0.0), room.x + radius)
    } else {
        (Vec2::new(0.0, if d.y > 0.0 { 1.0 } else { -1.0 }), room.y + radius)
    })
}

fn advance(scene: &mut World, dt: f32) {
    // Everything solid: has a body, an area and a shape
    let mut solids: Vec<(Entity, Shape)> = scene
        .query::<(Entity, &Position, Option<&Anchor>, Option<&Scale>, Option<&Rectangle>, Option<&Circle>, Option<&Text>, &Body, &Area)>()
        .iter()
        .filter_map(|(entity, pos, anchor, scale, rect, circle, text, _, _)| {
            shape_of(pos, anchor, scale, rect, circle, text).map(|shape| (entity, shape))
        })
        .collect();

    let movers: Vec<Entity> = scene
        .query::<(Entity, &Body, &Position)>()
        .iter()
        .filter(|(_, body, _)| !body.is_static)
        .map(|(entity, _, _)| entity)
        .collect();

    for entity in movers {
        let Ok(mut body) = scene.get::<&mut Body>(entity) else { continue };
        body.velocity_y += GRAVITY * body.gravity_scale * dt;
        let mut velocity = Vec2::new(body.velocity_x, body.velocity_y);
        let mut grounded = false;

        let solid = solids.iter().position(|(e, _)| *e == entity);
        let travelled = match solid {
            None => velocity * dt,
            Some(me) => {
                let start = solids[me].1.center();
                let step = velocity * dt;
                let pieces = ((step.length() / MAX_PIECE).ceil() as usize).clamp(1, MAX_PIECES);
                let piece = step / pieces as f32;
                for _ in 0..pieces {
                    let mut shape = solids[me].1.moved(piece);
                    for _ in 0..PASSES {
                        let mut pushed = false;
                        for (i, (_, other)) in solids.iter().enumerate() {
                            if i == me {
                                continue;
                            }
                            if let Some((normal, depth)) = separation(&shape, other) {
                                shape = shape.moved(normal * depth);
                                // Stop moving into what it hit
                                let into = velocity.dot(normal);
                                if into < 0.0 {
                                    velocity -= normal * into;
                                }
                                // Pushed up (the screen's y points down): standing on something
                                grounded |= normal.y < -0.5;
                                pushed = true;
                            }
                        }
                        if !pushed {
                            break;
                        }
                    }
                    solids[me].1 = shape;
                }
                solids[me].1.center() - start
            }
        };

        body.velocity_x = velocity.x;
        body.velocity_y = velocity.y;
        body.grounded = grounded;
        drop(body);
        if let Ok(mut position) = scene.get::<&mut Position>(entity) {
            position.x += travelled.x;
            position.y += travelled.y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spawn(world: &mut World, x: f32, y: f32, body: Option<Body>, area: bool) -> Entity {
        let mut e = hecs::EntityBuilder::new();
        e.add(Position { x, y });
        e.add(Rectangle { width: 100.0, height: 20.0 });
        if let Some(body) = body {
            e.add(body);
        }
        if area {
            e.add(Area);
        }
        world.spawn(e.build())
    }

    const STATIC: Body = Body { is_static: true, gravity_scale: 1.0, jump_force: 640.0, velocity_x: 0.0, velocity_y: 0.0, grounded: false };

    fn dynamic() -> Body {
        Body::default()
    }

    fn run(world: &mut World, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            step(world, TIME_STEP);
        }
    }

    fn pos(world: &World, e: Entity) -> (f32, f32) {
        let p = world.get::<&Position>(e).unwrap();
        (p.x, p.y)
    }

    #[test]
    fn body_with_area_lands_on_a_solid_floor() {
        let mut world = World::new();
        let floor = spawn(&mut world, 100.0, 400.0, Some(STATIC), true);
        let falling = spawn(&mut world, 100.0, 0.0, Some(dynamic()), true);
        run(&mut world, 3.0);

        // Floor top is at y = 400; the falling box's top-left origin ends 20px above it.
        let (_, y) = pos(&world, falling);
        assert!((y - 380.0).abs() < 1.0, "expected to rest at y=380, got {y}");
        assert!(world.get::<&Body>(falling).unwrap().grounded);
        assert_eq!(pos(&world, floor).1, 400.0);
    }

    #[test]
    fn an_area_without_a_body_is_not_solid() {
        let mut world = World::new();
        spawn(&mut world, 100.0, 400.0, None, true);
        let falling = spawn(&mut world, 100.0, 0.0, Some(dynamic()), true);
        run(&mut world, 3.0);
        assert!(pos(&world, falling).1 > 600.0);
    }

    #[test]
    fn body_without_area_falls_through() {
        let mut world = World::new();
        spawn(&mut world, 100.0, 400.0, Some(STATIC), true);
        let ghost = spawn(&mut world, 100.0, 0.0, Some(dynamic()), false);
        run(&mut world, 3.0);
        assert!(pos(&world, ghost).1 > 600.0);
    }

    #[test]
    fn static_body_does_not_move() {
        let mut world = World::new();
        let wall = spawn(&mut world, 100.0, 50.0, Some(STATIC), true);
        run(&mut world, 2.0);
        assert_eq!(pos(&world, wall), (100.0, 50.0));
    }

    #[test]
    fn a_body_moved_by_a_script_continues_from_the_new_spot() {
        let mut world = World::new();
        let falling = spawn(&mut world, 100.0, 0.0, Some(dynamic()), true);
        run(&mut world, 0.5);
        world.get::<&mut Position>(falling).unwrap().x = 500.0;
        run(&mut world, 0.5);
        assert!((pos(&world, falling).0 - 500.0).abs() < 0.01);
    }

    #[test]
    fn velocity_moves_a_body_and_scripts_can_change_it() {
        let mut world = World::new();
        let ball = spawn(&mut world, 100.0, 0.0, Some(Body { velocity_x: 100.0, ..dynamic() }), false);
        run(&mut world, 1.0);
        let x = pos(&world, ball).0;
        assert!((x - 200.0).abs() < 2.0, "expected to travel 100px from x=100, got {x}");

        world.get::<&mut Body>(ball).unwrap().velocity_x = -100.0;
        run(&mut world, 1.0);
        let x = pos(&world, ball).0;
        assert!((x - 100.0).abs() < 2.0, "expected to travel back, got {x}");
        assert!(world.get::<&Body>(ball).unwrap().velocity_y > 0.0, "gravity should speed it up");
    }

    #[test]
    fn a_body_stops_against_a_wall_and_keeps_falling_along_it() {
        let mut world = World::new();
        // A tall wall from x=300
        let wall = world.spawn((Position { x: 300.0, y: -1000.0 }, Rectangle { width: 50.0, height: 3000.0 }, STATIC, Area));
        let runner = spawn(&mut world, 100.0, 0.0, Some(Body { velocity_x: 300.0, ..dynamic() }), true);
        run(&mut world, 2.0);
        let (x, y) = pos(&world, runner);
        // The runner is 100 wide, so it stops with its right edge at the wall
        assert!((x - 200.0).abs() < 0.5, "expected to stop at x=200, got {x}");
        assert_eq!(world.get::<&Body>(runner).unwrap().velocity_x, 0.0);
        assert!(y > 1000.0, "should keep falling alongside the wall, got {y}");
        assert_eq!(pos(&world, wall).0, 300.0);
    }

    #[test]
    fn fast_bodies_do_not_pass_through_thin_floors() {
        let mut world = World::new();
        world.spawn((Position { x: 0.0, y: 400.0 }, Rectangle { width: 500.0, height: 2.0 }, STATIC, Area));
        let bullet = spawn(&mut world, 100.0, 0.0, Some(Body { velocity_y: 5000.0, ..dynamic() }), true);
        run(&mut world, 1.0);
        assert!(pos(&world, bullet).1 < 400.0);
    }

    #[test]
    fn circles_rest_on_floors_and_scale_matters() {
        let mut world = World::new();
        spawn(&mut world, 0.0, 400.0, Some(STATIC), true);
        let ball = world.spawn((Position { x: 50.0, y: 0.0 }, Circle { radius: 25.0, fill: true }, Anchor::Center, Scale { x: 2.0, y: 2.0 }, dynamic(), Area));
        run(&mut world, 3.0);
        // Scaled to radius 50, centered on its position
        let y = pos(&world, ball).1;
        assert!((y - 350.0).abs() < 1.0, "expected the center at y=350, got {y}");
    }
}
