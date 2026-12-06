use std::cell::RefCell;

use hecs::World;

use crate::camera::Camera;
use crate::input::Input;
use crate::interp::Runtime;

thread_local! {
    pub static WORLD: RefCell<World> = RefCell::new(World::new());
    pub static INPUT: RefCell<Input> = RefCell::new(Input::default());
    pub static RUNTIME: RefCell<Runtime> = RefCell::new(Runtime::with_random(js_sys::Math::random));
    pub static CAMERA: RefCell<Camera> = RefCell::new(Camera::default());
}
