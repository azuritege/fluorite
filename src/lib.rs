mod camera;
mod components;
mod expr;
mod input;
mod interp;
mod physics;
mod renderer;
mod scene;
mod script;
mod state;

use std::cell::RefCell;
use std::rc::Rc;

use glam::Vec2;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

use renderer::Renderer;
use state::{CAMERA, INPUT, RUNTIME, WORLD};

type FrameCallback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

#[wasm_bindgen]
pub fn add(left: u32, right: u32) -> u32 {
    left + right
}

/// Replaces the current scene.
///
/// ```js
/// setScene({ objects: [{ name: "Object", components: [
///     { type: "position",  data: { x: 10, y: 10 } },
///     { type: "rectangle", data: { width: 50, height: 50 } },
/// ]}]});
/// ```
///
/// Supported components: position, rectangle, circle, text, anchor, outline,
/// camera (zoom), scale, rotation (degrees), opacity, area, body and behavior. Missing fields use the
/// editor's defaults. `area` adds a collider, and `body` makes the object move
/// under gravity (see the physics module). On error the existing scene is left
/// untouched.
///
/// A `behavior` component holds a script, run by fluorite: `Create` events run once
/// when the scene is set, `Update` events every frame (before physics), and `Destroy`
/// events when a script destroys the object. See the `script` module for the format.
/// Script errors are written to the console and stop that object's script.
///
/// An object with a `camera` component drives the camera every frame (the
/// first one wins if there are several): its zoom always applies, its
/// `position` is the world point shown at the center of the canvas, and its
/// `rotation` (degrees) rotates the view. A camera object without a `position`
/// or `rotation` leaves those to `setCameraPos` / `setCameraRotation`, and it
/// overrides `setCameraZoom`.
#[wasm_bindgen(js_name = setScene)]
pub fn set_scene(scene: &JsValue) -> Result<(), JsValue> {
    let mut world = scene::build(scene)?;
    // Create events run before physics starts, so they can set up starting positions.
    RUNTIME.with(|rt| {
        let mut rt = rt.borrow_mut();
        rt.reset();
        INPUT.with(|input| interp::start(&mut world, &mut rt, &input.borrow()));
        report(&mut rt);
    });
    WORLD.with(|w| *w.borrow_mut() = world);
    Ok(())
}

/// Sets the world position at the top-left of the canvas. A scene's `camera`
/// object with a `position` overrides this; see `setScene`.
#[wasm_bindgen(js_name = setCameraPos)]
pub fn set_camera_pos(x: f32, y: f32) {
    CAMERA.with(|c| c.borrow_mut().pos = Vec2::new(x, y));
}

/// Sets the zoom factor (1 = normal). Must be finite and greater than 0.
#[wasm_bindgen(js_name = setCameraZoom)]
pub fn set_camera_zoom(zoom: f32) -> Result<(), JsValue> {
    if !(zoom.is_finite() && zoom > 0.0) {
        return Err("zoom must be a finite number greater than 0".into());
    }
    CAMERA.with(|c| c.borrow_mut().zoom = zoom);
    Ok(())
}

/// Sets the camera rotation in radians, around the center of the canvas.
#[wasm_bindgen(js_name = setCameraRotation)]
pub fn set_camera_rotation(radians: f32) {
    CAMERA.with(|c| c.borrow_mut().rotation = radians);
}

/// Initializes the renderer on `canvas` and starts a `requestAnimationFrame`
/// loop that draws the current scene.
#[wasm_bindgen]
pub fn initialize(canvas: HtmlCanvasElement) -> Result<(), JsValue> {
    listen_for_input(&canvas)?;
    let mut renderer = Renderer::new(canvas.clone())?;
    let mut last: Option<f64> = None;

    // Self-referencing rAF closure.
    let f: FrameCallback = Rc::new(RefCell::new(None));
    let g = f.clone();
    *g.borrow_mut() = Some(Closure::new(move |now: f64| {
        let dt = last.map_or(0.0, |t| ((now - t) / 1000.0) as f32);
        last = Some(now);
        INPUT.with(|input| {
            let mut input = input.borrow_mut();
            input.screen = (canvas.client_width() as f32, canvas.client_height() as f32);
            input.update_gamepad(poll_gamepad().as_ref());
        });
        WORLD.with(|w| {
            let mut world = w.borrow_mut();
            RUNTIME.with(|rt| {
                let mut rt = rt.borrow_mut();
                INPUT.with(|input| interp::update(&mut world, &mut rt, &input.borrow(), dt.min(0.25) as f64));
                report(&mut rt);
            });
            physics::step(&mut world, dt);
        });
        INPUT.with(|input| input.borrow_mut().end_frame());
        renderer.draw();
        request_animation_frame(f.borrow().as_ref().unwrap());
    }));
    request_animation_frame(g.borrow().as_ref().unwrap());
    Ok(())
}

/// The first connected gamepad, if any. Browsers only show one after a button is pressed on it.
fn poll_gamepad() -> Option<input::PadFrame> {
    let pads = web_sys::window()?.navigator().get_gamepads().ok()?;
    let pad = pads.iter().find_map(|p| p.dyn_into::<web_sys::Gamepad>().ok().filter(|p| p.connected()))?;
    let numbers = |list: js_sys::Array| list.iter().map(|v| v.as_f64().unwrap_or(0.0) as f32).collect::<Vec<_>>();
    let buttons: Vec<web_sys::GamepadButton> = pad.buttons().iter().filter_map(|b| b.dyn_into().ok()).collect();
    Some(input::PadFrame {
        buttons: buttons.iter().map(|b| b.pressed()).collect(),
        values: buttons.iter().map(|b| b.value() as f32).collect(),
        axes: numbers(pad.axes()),
    })
}

fn request_animation_frame(f: &Closure<dyn FnMut(f64)>) {
    web_sys::window()
        .expect("no window")
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("rAF failed");
}

/// Shows what scripts logged, and their errors, in the browser console.
fn report(rt: &mut interp::Runtime) {
    for message in rt.logs.drain(..) {
        web_sys::console::log_1(&message.into());
    }
    for error in rt.errors.drain(..) {
        web_sys::console::error_1(&format!("behavior error: {error}").into());
    }
}

/// Keys are heard on the whole page (except while typing in a field); the mouse on the canvas.
fn listen_for_input(canvas: &HtmlCanvasElement) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;

    let on_key_down = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(|e: web_sys::KeyboardEvent| {
        if !typing_in_field(&e) {
            INPUT.with(|i| i.borrow_mut().press(input::normalize_key(&e.key())));
        }
    });
    window.add_event_listener_with_callback("keydown", on_key_down.as_ref().unchecked_ref())?;
    on_key_down.forget();

    let on_key_up = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(|e: web_sys::KeyboardEvent| {
        INPUT.with(|i| i.borrow_mut().release(input::normalize_key(&e.key())));
    });
    window.add_event_listener_with_callback("keyup", on_key_up.as_ref().unchecked_ref())?;
    on_key_up.forget();

    // Keys held while the window loses focus would otherwise stay down.
    let on_blur = Closure::<dyn FnMut()>::new(|| INPUT.with(|i| i.borrow_mut().release_all()));
    window.add_event_listener_with_callback("blur", on_blur.as_ref().unchecked_ref())?;
    on_blur.forget();

    // Pointer events cover mouse, touch and pen. (Touch screens send no mousemove, and
    // only send mouse events after the finger lifts.) A touch counts as the left button.
    let target = canvas.clone();
    let on_down = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
        let rect = target.get_bounding_client_rect();
        INPUT.with(|i| {
            let mut input = i.borrow_mut();
            // A finger has no hover, so the position is only known once it lands
            input.mouse = ((e.client_x() as f64 - rect.left()) as f32, (e.client_y() as f64 - rect.top()) as f32);
            input.press(format!("mouse{}", e.button().clamp(0, 2)));
        });
    });
    canvas.add_event_listener_with_callback("pointerdown", on_down.as_ref().unchecked_ref())?;
    on_down.forget();

    // Holding a finger down would otherwise select text or open iOS's callout menu, and the
    // browser then takes the touch over and cancels the pointer.
    for event in ["contextmenu", "selectstart"] {
        let block = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| e.prevent_default());
        canvas.add_event_listener_with_callback(event, block.as_ref().unchecked_ref())?;
        block.forget();
    }

    // Moves are heard on the window so a drag that leaves the canvas keeps tracking.
    let target = canvas.clone();
    let on_move = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
        let rect = target.get_bounding_client_rect();
        INPUT.with(|i| i.borrow_mut().mouse = ((e.client_x() as f64 - rect.left()) as f32, (e.client_y() as f64 - rect.top()) as f32));
    });
    window.add_event_listener_with_callback("pointermove", on_move.as_ref().unchecked_ref())?;
    on_move.forget();

    let on_up = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(|e: web_sys::PointerEvent| {
        INPUT.with(|i| i.borrow_mut().release(format!("mouse{}", e.button().clamp(0, 2))));
    });
    window.add_event_listener_with_callback("pointerup", on_up.as_ref().unchecked_ref())?;
    // A cancelled touch (a call comes in, the browser takes over) releases it too
    let on_cancel = Closure::<dyn FnMut()>::new(|| INPUT.with(|i| i.borrow_mut().release_all()));
    window.add_event_listener_with_callback("pointercancel", on_cancel.as_ref().unchecked_ref())?;
    on_up.forget();
    on_cancel.forget();
    Ok(())
}

fn typing_in_field(e: &web_sys::KeyboardEvent) -> bool {
    e.target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|el| matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT"))
}
