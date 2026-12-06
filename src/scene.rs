//! Builds an ECS world from a JS scene object.

use hecs::{EntityBuilder, World};
use js_sys::{Array, Reflect};
use wasm_bindgen::prelude::*;

use crate::components::*;
use crate::script;

const SHAPES: [&str; 3] = ["rectangle", "circle", "text"];

pub fn build(scene: &JsValue) -> Result<World, String> {
    let mut world = World::new();
    let objects: Array = req(scene, "objects")?
        .dyn_into()
        .map_err(|_| "`objects` must be an array".to_string())?;
    for (i, object) in objects.iter().enumerate() {
        spawn_object(&mut world, &object).map_err(|e| {
            let name = field(&object, "name").and_then(|n| n.as_string());
            format!("object {}: {e}", name.unwrap_or_else(|| format!("#{i}")))
        })?;
    }
    Ok(world)
}

fn spawn_object(world: &mut World, object: &JsValue) -> Result<(), String> {
    let components: Array = req(object, "components")?
        .dyn_into()
        .map_err(|_| "`components` must be an array".to_string())?;

    let mut entity = EntityBuilder::new();
    entity.add(Name(string(object, "name", "").unwrap_or_default()));
    let mut seen: Vec<String> = Vec::new();
    for component in components.iter() {
        let kind = req(&component, "type")?
            .as_string()
            .ok_or("component `type` must be a string")?;
        if seen.contains(&kind) {
            return Err(format!("duplicate component `{kind}`"));
        }
        // `area` has no args, so `data` is optional.
        let data = field(&component, "data").unwrap_or_else(|| js_sys::Object::new().into());
        let d = &data;
        let ctx = |e: String| format!("{kind}: {e}");

        match kind.as_str() {
            "position" => entity.add(Position { x: num(d, "x", 0.0).map_err(ctx)?, y: num(d, "y", 0.0).map_err(ctx)? }),
            "rectangle" => entity.add(Rectangle {
                width: num(d, "width", 50.0).map_err(ctx)?,
                height: num(d, "height", 50.0).map_err(ctx)?,
            }),
            "circle" => entity.add(Circle {
                radius: num(d, "radius", 25.0).map_err(ctx)?,
                fill: boolean(d, "fill", true).map_err(ctx)?,
            }),
            "text" => entity.add(Text {
                text: string(d, "text", "Text").map_err(ctx)?,
                size: num(d, "size", 24.0).map_err(ctx)?,
            }),
            "camera" => {
                let zoom = num(d, "zoom", 1.0).map_err(ctx)?;
                if zoom <= 0.0 {
                    return Err("camera: `zoom` must be greater than 0".into());
                }
                entity.add(Camera { zoom })
            }
            "anchor" => {
                let s = string(d, "anchor", "topleft").map_err(ctx)?;
                entity.add(Anchor::parse(&s).ok_or_else(|| format!("anchor: unknown origin `{s}`"))?)
            }
            "outline" => {
                let c = string(d, "color", "#ffffff").map_err(ctx)?;
                entity.add(Outline {
                    width: num(d, "width", 2.0).map_err(ctx)?,
                    color: parse_color(&c).ok_or_else(|| format!("outline: invalid color `{c}`"))?,
                })
            }
            "scale" => entity.add(Scale { x: num(d, "x", 1.0).map_err(ctx)?, y: num(d, "y", 1.0).map_err(ctx)? }),
            "rotation" => entity.add(Rotation { angle: num(d, "angle", 0.0).map_err(ctx)? }),
            "opacity" => entity.add(Opacity { opacity: num(d, "opacity", 1.0).map_err(ctx)?.clamp(0.0, 1.0) }),
            "behavior" => entity.add(script::parse(d).map_err(ctx)?),
            "area" => entity.add(Area),
            "body" => entity.add(Body {
                is_static: boolean(d, "isStatic", false).map_err(ctx)?,
                velocity_x: num(d, "velocityX", 0.0).map_err(ctx)?,
                velocity_y: num(d, "velocityY", 0.0).map_err(ctx)?,
                gravity_scale: num(d, "gravityScale", 1.0).map_err(ctx)?,
                jump_force: num(d, "jumpForce", 640.0).map_err(ctx)?,
                grounded: false,
            }),
            other => return Err(format!("unknown component type `{other}`")),
        };
        seen.push(kind);
    }

    let has = |name: &str| seen.iter().any(|s| s == name);
    let has_shape = SHAPES.iter().any(|s| has(s));
    if has("area") && !(has("position") && has_shape) {
        return Err("area requires position and one of rectangle, circle, text".into());
    }
    if has("body") && !has("position") {
        return Err("body requires position".into());
    }

    world.spawn(entity.build());
    Ok(())
}

/// The property, or `None` when it is missing, `undefined` or `null`.
fn field(target: &JsValue, key: &str) -> Option<JsValue> {
    Reflect::get(target, &key.into()).ok().filter(|v| !v.is_undefined() && !v.is_null())
}

fn req(target: &JsValue, key: &str) -> Result<JsValue, String> {
    field(target, key).ok_or_else(|| format!("missing `{key}`"))
}

fn num(d: &JsValue, key: &str, default: f32) -> Result<f32, String> {
    match field(d, key) {
        None => Ok(default),
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() => Ok(n as f32),
            _ => Err(format!("`{key}` must be a finite number")),
        },
    }
}

fn string(d: &JsValue, key: &str, default: &str) -> Result<String, String> {
    match field(d, key) {
        None => Ok(default.to_string()),
        Some(v) => v.as_string().ok_or_else(|| format!("`{key}` must be a string")),
    }
}

/// Accepts a boolean, or the strings "true"/"false" (what the editor's select sends).
fn boolean(d: &JsValue, key: &str, default: bool) -> Result<bool, String> {
    match field(d, key) {
        None => Ok(default),
        Some(v) => v
            .as_bool()
            .or_else(|| match v.as_string().as_deref() {
                Some("true") => Some(true),
                Some("false") => Some(false),
                _ => None,
            })
            .ok_or_else(|| format!("`{key}` must be true or false")),
    }
}

/// Parses `#rgb` or `#rrggbb` into 0..1 RGB.
pub fn parse_color(s: &str) -> Option<[f32; 3]> {
    let hex = s.strip_prefix('#')?;
    if !hex.is_ascii() {
        return None;
    }
    let digits: Vec<u8> = match hex.len() {
        3 => hex.chars().map(|c| c.to_digit(16).map(|v| (v * 17) as u8)).collect::<Option<_>>()?,
        6 => (0..3)
            .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok())
            .collect::<Option<_>>()?,
        _ => return None,
    };
    Some([digits[0] as f32 / 255.0, digits[1] as f32 / 255.0, digits[2] as f32 / 255.0])
}
