use std::collections::{HashMap, HashSet};

use glam::{Mat4, Vec2};
use wasm_bindgen::prelude::*;
use web_sys::{
    CanvasRenderingContext2d, HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlProgram,
    WebGlShader, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject,
};

use crate::camera::{self, Camera};
use crate::components::*;
use crate::state::{CAMERA, WORLD};

const VERT_SRC: &str = include_str!("shaders/quad.vert");
const FRAG_SRC: &str = include_str!("shaders/quad.frag");

/// Text is rasterized at this multiple of its size so it stays sharp when zoomed.
const TEXT_SCALE: f32 = 2.0;

const MODE_RECT: i32 = 0;
const MODE_CIRCLE: i32 = 1;
const MODE_TEXT: i32 = 2;

struct Uniforms {
    model: WebGlUniformLocation,
    view: WebGlUniformLocation,
    projection: WebGlUniformLocation,
    mode: WebGlUniformLocation,
    size: WebGlUniformLocation,
    fill: WebGlUniformLocation,
    outline_width: WebGlUniformLocation,
    outline_color: WebGlUniformLocation,
    opacity: WebGlUniformLocation,
    texture: WebGlUniformLocation,
}

struct TextTexture {
    texture: WebGlTexture,
    /// Size in world units (before the object's `Scale`).
    size: Vec2,
}

/// Everything about an object that is not its shape.
struct Style {
    pos: Vec2,
    anchor: Anchor,
    outline: Option<Outline>,
    scale: Vec2,
    /// Degrees.
    rotation: f32,
    opacity: f32,
}

pub struct Renderer {
    gl: Gl,
    canvas: HtmlCanvasElement,
    program: WebGlProgram,
    vao: WebGlVertexArrayObject,
    u: Uniforms,
    text_canvas: HtmlCanvasElement,
    text_ctx: CanvasRenderingContext2d,
    text_cache: HashMap<(String, u32), TextTexture>,
}

impl Renderer {
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, JsValue> {
        let gl: Gl = canvas
            .get_context("webgl2")?
            .ok_or("WebGL2 is not supported")?
            .dyn_into()?;

        let program = link_program(&gl, VERT_SRC, FRAG_SRC)?;
        let uniform = |name: &str| {
            gl.get_uniform_location(&program, name)
                .ok_or_else(|| format!("missing uniform {name}"))
        };
        let u = Uniforms {
            model: uniform("u_model")?,
            view: uniform("u_view")?,
            projection: uniform("u_projection")?,
            mode: uniform("u_mode")?,
            size: uniform("u_size")?,
            fill: uniform("u_fill")?,
            outline_width: uniform("u_outline_width")?,
            outline_color: uniform("u_outline_color")?,
            opacity: uniform("u_opacity")?,
            texture: uniform("u_texture")?,
        };

        let vao = gl.create_vertex_array().ok_or("failed to create VAO")?;
        gl.bind_vertex_array(Some(&vao));
        let buffer = gl.create_buffer().ok_or("failed to create buffer")?;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
        let pos = gl.get_attrib_location(&program, "a_position") as u32;
        gl.enable_vertex_attrib_array(pos);
        gl.vertex_attrib_pointer_with_i32(pos, 2, Gl::FLOAT, false, 0, 0);

        // Unit quad (two triangles), scaled and placed by the model matrix.
        #[rustfmt::skip]
        let quad: [f32; 12] = [
            0.0, 0.0,  1.0, 0.0,  0.0, 1.0,
            0.0, 1.0,  1.0, 0.0,  1.0, 1.0,
        ];
        // SAFETY: the view is consumed immediately by buffer_data, before any allocation.
        unsafe {
            let view = js_sys::Float32Array::view(&quad);
            gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &view, Gl::STATIC_DRAW);
        }

        // Scratch 2D canvas used to rasterize text into textures.
        let text_canvas: HtmlCanvasElement = web_sys::window()
            .and_then(|w| w.document())
            .ok_or("no document")?
            .create_element("canvas")?
            .dyn_into()?;
        let text_ctx: CanvasRenderingContext2d = text_canvas
            .get_context("2d")?
            .ok_or("2D canvas is not supported")?
            .dyn_into()?;

        Ok(Self { gl, canvas, program, vao, u, text_canvas, text_ctx, text_cache: HashMap::new() })
    }

    pub fn draw(&mut self) {
        // Match the drawing buffer (and viewport) to the element's displayed size.
        let w = self.canvas.client_width().max(1) as u32;
        let h = self.canvas.client_height().max(1) as u32;
        if self.canvas.width() != w || self.canvas.height() != h {
            self.canvas.set_width(w);
            self.canvas.set_height(h);
        }
        let size = Vec2::new(w as f32, h as f32);

        let gl = &self.gl;
        gl.viewport(0, 0, w as i32, h as i32);
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA); // premultiplied alpha

        gl.use_program(Some(&self.program));
        gl.bind_vertex_array(Some(&self.vao));
        gl.uniform1i(Some(&self.u.texture), 0);
        let view = current_camera(size).view(size);
        gl.uniform_matrix4fv_with_f32_array(Some(&self.u.view), false, &view.to_cols_array());
        let projection = camera::projection(size);
        gl.uniform_matrix4fv_with_f32_array(Some(&self.u.projection), false, &projection.to_cols_array());

        let mut used = HashSet::new();
        WORLD.with(|world| {
            let world = world.borrow();
            let mut query = world.query::<(
                &Position,
                Option<&Rectangle>,
                Option<&Circle>,
                Option<&Text>,
                Option<&Anchor>,
                Option<&Outline>,
                Option<&Scale>,
                Option<&Rotation>,
                Option<&Opacity>,
            )>();
            for (pos, rect, circle, text, anchor, outline, scale, rotation, opacity) in query.iter() {
                let style = Style {
                    pos: Vec2::new(pos.x, pos.y),
                    anchor: anchor.copied().unwrap_or_default(),
                    outline: outline.copied(),
                    scale: scale.map_or(Vec2::ONE, |s| Vec2::new(s.x, s.y)),
                    rotation: rotation.map_or(0.0, |r| r.angle),
                    opacity: opacity.map_or(1.0, |o| o.opacity),
                };
                if let Some(r) = rect {
                    self.submit(MODE_RECT, Vec2::new(r.width, r.height), true, &style, None);
                }
                if let Some(c) = circle {
                    let d = c.radius * 2.0;
                    self.submit(MODE_CIRCLE, Vec2::new(d, d), c.fill, &style, None);
                }
                if let Some(t) = text.filter(|t| !t.text.is_empty() && t.size > 0.0) {
                    let key = (t.text.clone(), t.size.to_bits());
                    if let Ok(tex) = self.text_texture(&key, t) {
                        let (texture, size) = (tex.texture.clone(), tex.size);
                        self.submit(MODE_TEXT, size, true, &style, Some(&texture));
                    }
                    used.insert(key);
                }
            }
        });

        // Drop textures for text that is no longer on screen.
        let stale: Vec<_> = self.text_cache.keys().filter(|k| !used.contains(*k)).cloned().collect();
        for key in stale {
            if let Some(tex) = self.text_cache.remove(&key) {
                self.gl.delete_texture(Some(&tex.texture));
            }
        }
    }

    /// Draws one shape of the given local `size`, positioned by `style`.
    fn submit(&self, mode: i32, size: Vec2, fill: bool, style: &Style, texture: Option<&WebGlTexture>) {
        let gl = &self.gl;
        let model = Mat4::from_translation(style.pos.extend(0.0))
            * Mat4::from_rotation_z(style.rotation.to_radians())
            * Mat4::from_scale(style.scale.extend(1.0))
            * Mat4::from_translation((-style.anchor.factor() * size).extend(0.0))
            * Mat4::from_scale(size.extend(1.0));
        gl.uniform_matrix4fv_with_f32_array(Some(&self.u.model), false, &model.to_cols_array());

        // A hollow circle needs a stroke to be visible, so it falls back to the default outline.
        let outline = style.outline.or_else(|| (!fill).then(Outline::default));
        let (ow, oc) = match (mode, outline) {
            (MODE_TEXT, _) | (_, None) => (0.0, [1.0; 3]),
            (_, Some(o)) => (o.width.max(0.0), o.color),
        };

        gl.uniform1i(Some(&self.u.mode), mode);
        gl.uniform2f(Some(&self.u.size), size.x, size.y);
        gl.uniform1i(Some(&self.u.fill), fill as i32);
        gl.uniform1f(Some(&self.u.outline_width), ow);
        gl.uniform3f(Some(&self.u.outline_color), oc[0], oc[1], oc[2]);
        gl.uniform1f(Some(&self.u.opacity), style.opacity);
        if let Some(texture) = texture {
            gl.active_texture(Gl::TEXTURE0);
            gl.bind_texture(Gl::TEXTURE_2D, Some(texture));
        }
        gl.draw_arrays(Gl::TRIANGLES, 0, 6);
    }

    /// Rasterizes `text` into a texture, cached by text and size.
    fn text_texture(&mut self, key: &(String, u32), text: &Text) -> Result<&TextTexture, JsValue> {
        if !self.text_cache.contains_key(key) {
            let px = text.size * TEXT_SCALE;
            let font = format!("{px}px sans-serif");
            let ctx = &self.text_ctx;
            ctx.set_font(&font);
            let width = (ctx.measure_text(&text.text)?.width().ceil() as u32).max(1);
            let height = ((px * 1.3).ceil() as u32).max(1);

            // Resizing the canvas resets the context state.
            self.text_canvas.set_width(width);
            self.text_canvas.set_height(height);
            ctx.set_font(&font);
            ctx.set_fill_style_str("#fff");
            ctx.set_text_baseline("middle");
            ctx.fill_text(&text.text, 0.0, height as f64 / 2.0)?;

            let gl = &self.gl;
            let texture = gl.create_texture().ok_or("failed to create texture")?;
            gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
            gl.pixel_storei(Gl::UNPACK_PREMULTIPLY_ALPHA_WEBGL, 1);
            gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(
                Gl::TEXTURE_2D,
                0,
                Gl::RGBA as i32,
                Gl::RGBA,
                Gl::UNSIGNED_BYTE,
                &self.text_canvas,
            )?;
            gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, Gl::LINEAR as i32);
            gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAG_FILTER, Gl::LINEAR as i32);
            gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE as i32);
            gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE as i32);

            let size = Vec2::new(width as f32, height as f32) / TEXT_SCALE;
            self.text_cache.insert(key.clone(), TextTexture { texture, size });
        }
        Ok(&self.text_cache[key])
    }
}

/// The camera to render with: the `setCamera*` state, overridden by a `camera` object if the scene has one.
fn current_camera(size: Vec2) -> Camera {
    let mut camera = CAMERA.with(|c| *c.borrow());
    WORLD.with(|world| {
        let world = world.borrow();
        let mut query = world.query::<(&crate::components::Camera, Option<&Position>, Option<&Rotation>)>();
        if let Some((cam, pos, rotation)) = query.iter().next() {
            camera.zoom = cam.zoom;
            if let Some(pos) = pos {
                // `Camera::pos` is the top-left of the view, so subtract half the canvas.
                camera.pos = Vec2::new(pos.x, pos.y) - size / 2.0;
            }
            if let Some(rotation) = rotation {
                camera.rotation = rotation.angle.to_radians();
            }
        }
    });
    camera
}

fn compile_shader(gl: &Gl, kind: u32, src: &str) -> Result<WebGlShader, String> {
    let shader = gl.create_shader(kind).ok_or("failed to create shader")?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    if gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS).as_bool().unwrap_or(false) {
        Ok(shader)
    } else {
        Err(gl.get_shader_info_log(&shader).unwrap_or_default())
    }
}

fn link_program(gl: &Gl, vert: &str, frag: &str) -> Result<WebGlProgram, String> {
    let v = compile_shader(gl, Gl::VERTEX_SHADER, vert)?;
    let f = compile_shader(gl, Gl::FRAGMENT_SHADER, frag)?;
    let program = gl.create_program().ok_or("failed to create program")?;
    gl.attach_shader(&program, &v);
    gl.attach_shader(&program, &f);
    gl.link_program(&program);
    if gl.get_program_parameter(&program, Gl::LINK_STATUS).as_bool().unwrap_or(false) {
        Ok(program)
    } else {
        Err(gl.get_program_info_log(&program).unwrap_or_default())
    }
}
