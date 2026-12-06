//! Keyboard, mouse and gamepad state that behavior scripts can check.

use std::collections::HashSet;

/// `pressed` and `released` only hold what happened since the last frame.
#[derive(Default)]
pub struct Input {
    pub down: HashSet<String>,
    pub pressed: HashSet<String>,
    pub released: HashSet<String>,
    pub mouse: (f32, f32),
    pub pad: PadAxes,
    /// Canvas size in pixels (SW and SH in expressions).
    pub screen: (f32, f32),
}

/// Mouse buttons are stored as keys called "mouse0" (left), "mouse1" (middle) and "mouse2" (right).
pub fn mouse_key(button: &str) -> Option<&'static str> {
    match button {
        "left" => Some("mouse0"),
        "middle" => Some("mouse1"),
        "right" => Some("mouse2"),
        _ => None,
    }
}

/// The gamepad buttons scripts know, in the order of the standard layout
/// (https://w3c.github.io/gamepad/#remapping). They are stored as keys called "pad:a" and so on.
pub const PAD_BUTTONS: [&str; 16] = [
    "a", "b", "x", "y", "lb", "rb", "lt", "rt", "back", "start", "leftstick", "rightstick", "up", "down", "left", "right",
];

/// The key a script's gamepad button is stored as.
pub fn pad_key(button: &str) -> Option<String> {
    PAD_BUTTONS.contains(&button).then(|| format!("pad:{button}"))
}

/// Sticks lean from -1 to 1 (down and right are positive, like the screen); triggers go from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadAxes {
    pub left_x: f32,
    pub left_y: f32,
    pub right_x: f32,
    pub right_y: f32,
    pub left_trigger: f32,
    pub right_trigger: f32,
}

impl PadAxes {
    /// `gamepad.leftX` and friends.
    pub fn get(&self, name: &str) -> Option<f32> {
        Some(match name {
            "leftX" => self.left_x,
            "leftY" => self.left_y,
            "rightX" => self.right_x,
            "rightY" => self.right_y,
            "leftTrigger" => self.left_trigger,
            "rightTrigger" => self.right_trigger,
            _ => return None,
        })
    }
}

/// What a gamepad reports: which buttons are held, how far each is pressed, and the stick axes.
#[derive(Clone, Debug, Default)]
pub struct PadFrame {
    pub buttons: Vec<bool>,
    pub values: Vec<f32>,
    pub axes: Vec<f32>,
}

/// Sticks rarely rest at exactly 0, so small leans count as none.
const DEADZONE: f32 = 0.15;

fn stick(value: Option<&f32>) -> f32 {
    value.copied().filter(|v| v.abs() >= DEADZONE).unwrap_or(0.0)
}

/// "A" and "a" are the same key, and the space bar is "Space".
pub fn normalize_key(key: &str) -> String {
    if key == " " {
        "Space".into()
    } else if key.chars().count() == 1 {
        key.to_lowercase()
    } else {
        key.to_string()
    }
}

impl Input {
    pub fn press(&mut self, key: String) {
        if self.down.insert(key.clone()) {
            self.pressed.insert(key);
        }
    }

    pub fn release(&mut self, key: String) {
        if self.down.remove(&key) {
            self.released.insert(key);
        }
    }

    /// Takes in the gamepad as of this frame (`None` when none is connected).
    pub fn update_gamepad(&mut self, frame: Option<&PadFrame>) {
        for (index, name) in PAD_BUTTONS.iter().enumerate() {
            let held = frame.and_then(|f| f.buttons.get(index)).copied().unwrap_or(false);
            let key = format!("pad:{name}");
            if held {
                self.press(key);
            } else {
                self.release(key);
            }
        }
        let axis = |i: usize| frame.map_or(0.0, |f| stick(f.axes.get(i)));
        let trigger = |i: usize| frame.and_then(|f| f.values.get(i)).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        self.pad = PadAxes {
            left_x: axis(0),
            left_y: axis(1),
            right_x: axis(2),
            right_y: axis(3),
            left_trigger: trigger(6),
            right_trigger: trigger(7),
        };
    }

    pub fn release_all(&mut self) {
        for key in std::mem::take(&mut self.down) {
            self.released.insert(key);
        }
    }

    /// Call at the end of each frame.
    pub fn end_frame(&mut self) {
        self.pressed.clear();
        self.released.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressed_lasts_one_frame_and_down_lasts_until_release() {
        let mut input = Input::default();
        input.press("a".into());
        input.press("a".into()); // key repeat doesn't count again
        assert!(input.down.contains("a") && input.pressed.contains("a"));
        input.end_frame();
        assert!(input.down.contains("a") && !input.pressed.contains("a"));
        input.release("a".into());
        assert!(!input.down.contains("a") && input.released.contains("a"));
    }

    #[test]
    fn normalizes_keys() {
        assert_eq!(normalize_key("A"), "a");
        assert_eq!(normalize_key(" "), "Space");
        assert_eq!(normalize_key("ArrowLeft"), "ArrowLeft");
    }

    #[test]
    fn gamepad_buttons_and_sticks() {
        let mut input = Input::default();
        let mut frame = PadFrame { buttons: vec![false; 17], values: vec![0.0; 17], axes: vec![0.0, 0.1, 0.9, -0.5] };
        frame.buttons[0] = true; // A
        frame.values[7] = 0.5;
        input.update_gamepad(Some(&frame));
        assert!(input.down.contains("pad:a") && input.pressed.contains("pad:a"));
        assert_eq!((input.pad.left_y, input.pad.right_x, input.pad.right_y), (0.0, 0.9, -0.5), "small leans are ignored");
        assert_eq!(input.pad.get("rightTrigger"), Some(0.5));
        input.end_frame();
        input.update_gamepad(Some(&frame));
        assert!(!input.pressed.contains("pad:a"), "holding is not pressing again");
        // Unplugging lets go of everything
        input.update_gamepad(None);
        assert!(input.released.contains("pad:a") && !input.down.contains("pad:a"));
        assert_eq!(input.pad, PadAxes::default());
        assert_eq!(pad_key("start").as_deref(), Some("pad:start"));
        assert_eq!(pad_key("nope"), None);
    }
}
