use glam::{Mat4, Vec2, Vec3};

/// A 2D camera. Produces the view matrix.
///
/// `pos` is the world position shown at the top-left of the canvas, so the
/// default camera makes world coordinates equal canvas pixels. `zoom` and
/// `rotation` pivot around the center of the canvas.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub pos: Vec2,
    pub zoom: f32,
    /// Radians, positive is clockwise on screen.
    pub rotation: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self { pos: Vec2::ZERO, zoom: 1.0, rotation: 0.0 }
    }
}

impl Camera {
    /// World space -> pixel space, for a canvas of `size` pixels.
    pub fn view(&self, size: Vec2) -> Mat4 {
        let center = (size / 2.0).extend(0.0);
        Mat4::from_translation(center)
            * Mat4::from_rotation_z(-self.rotation)
            * Mat4::from_scale(Vec3::splat(self.zoom))
            * Mat4::from_translation(-center)
            * Mat4::from_translation(-self.pos.extend(0.0))
    }
}

/// Orthographic projection: pixel space (origin top-left, y down) -> clip space.
pub fn projection(size: Vec2) -> Mat4 {
    glam::camera::rh::proj::opengl::orthographic(0.0, size.x, size.y, 0.0, -1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Vec2 = Vec2::new(800.0, 600.0);

    fn project(camera: &Camera, p: Vec2) -> Vec2 {
        camera.view(SIZE).transform_point3(p.extend(0.0)).truncate()
    }

    #[test]
    fn default_camera_is_identity() {
        let p = project(&Camera::default(), Vec2::new(10.0, 20.0));
        assert!(p.abs_diff_eq(Vec2::new(10.0, 20.0), 1e-4));
    }

    #[test]
    fn centered_camera_puts_its_target_mid_screen_at_any_zoom_and_rotation() {
        let target = Vec2::new(1000.0, -300.0);
        let camera = Camera { pos: target - SIZE / 2.0, zoom: 2.5, rotation: 0.7 };
        assert!(project(&camera, target).abs_diff_eq(SIZE / 2.0, 1e-3));
    }

    #[test]
    fn clockwise_rotation_moves_the_view_clockwise() {
        // Camera rotated 90 degrees clockwise: a point to the right of the
        // center appears above it (the world turns counter-clockwise).
        let camera = Camera { rotation: std::f32::consts::FRAC_PI_2, ..Camera::default() };
        let p = project(&camera, SIZE / 2.0 + Vec2::new(100.0, 0.0));
        assert!(p.abs_diff_eq(SIZE / 2.0 + Vec2::new(0.0, -100.0), 1e-3), "{p}");
    }
}
