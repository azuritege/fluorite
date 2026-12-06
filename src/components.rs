//! ECS components. Names and fields mirror the website's component definitions.

use glam::Vec2;

/// The object's name, so scripts can find it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Name(pub String);

/// Position of an object, in pixels (world space).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rectangle {
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub radius: f32,
    /// `false` draws only the outline ring.
    pub fill: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub text: String,
    pub size: f32,
}

/// Makes the object the camera. Sets the zoom (1 = normal, larger zooms in);
/// the object's `Position` is the world point at the center of the canvas and
/// its `Rotation` rotates the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub zoom: f32,
}

/// Which point of the shape sits at the object's `Position`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Anchor {
    #[default]
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BotLeft,
    Bot,
    BotRight,
}

impl Anchor {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "topleft" => Self::TopLeft,
            "top" => Self::Top,
            "topright" => Self::TopRight,
            "left" => Self::Left,
            "center" => Self::Center,
            "right" => Self::Right,
            "botleft" => Self::BotLeft,
            "bot" => Self::Bot,
            "botright" => Self::BotRight,
            _ => return None,
        })
    }

    /// The anchor point as a fraction of the shape's size (0..1 on each axis).
    pub fn factor(self) -> Vec2 {
        let (x, y) = match self {
            Self::TopLeft => (0.0, 0.0),
            Self::Top => (0.5, 0.0),
            Self::TopRight => (1.0, 0.0),
            Self::Left => (0.0, 0.5),
            Self::Center => (0.5, 0.5),
            Self::Right => (1.0, 0.5),
            Self::BotLeft => (0.0, 1.0),
            Self::Bot => (0.5, 1.0),
            Self::BotRight => (1.0, 1.0),
        };
        Vec2::new(x, y)
    }
}

/// Stroke drawn just inside the shape's edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    pub width: f32,
    /// Linear RGB, 0..1.
    pub color: [f32; 3],
}

impl Default for Outline {
    fn default() -> Self {
        Self { width: 2.0, color: [1.0; 3] }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub x: f32,
    pub y: f32,
}

/// Rotation around the anchor, in degrees (clockwise on screen).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rotation {
    pub angle: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opacity {
    pub opacity: f32,
}

/// Marks an object as collidable. Stored only; no collision system yet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area;

/// Physics body, like KAPLAY's: pulled down by gravity, moves at its velocity (pixels per
/// second) and, with an `Area`, is solid. See the physics module.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub is_static: bool,
    pub velocity_x: f32,
    pub velocity_y: f32,
    /// How strongly gravity pulls: 1 is normal, 0 floats.
    pub gravity_scale: f32,
    /// The upward speed a jump gives.
    pub jump_force: f32,
    /// Standing on something, as of the last physics step. Only physics sets this.
    pub grounded: bool,
}

impl Default for Body {
    fn default() -> Self {
        Self { is_static: false, velocity_x: 0.0, velocity_y: 0.0, gravity_scale: 1.0, jump_force: 640.0, grounded: false }
    }
}
