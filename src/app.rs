use std::f64;

use glfw::{Key, Modifiers, MouseButton, PWindow};

use crate::{
    math::vector::{Matrix3, Vector2, Vector3},
    rendering::{shaders::ShaderProgram, vao::Vao},
    ttf::font::{GlyphData, TtfFont},
};

#[derive(Default, Copy, Clone)]
pub struct Transform {
    position: Vector2<f64>,
    // base 2
    zoom_exponent: f64,
}

impl Transform {
    fn get_zoom(&self) -> f64 {
        self.zoom_exponent.exp2()
    }
}

#[derive(Default)]
pub struct Camera {
    current: Transform,
    target: Transform,
    default: Transform,
    min_zoom_exponent: f64,
    max_zoom_exponent: f64,
    // the higher the value, the more smoothed-out the movement is
    smooth_time: f64,
}

impl Camera {
    pub fn translate(&mut self, offset: Vector2<f64>) {
        self.target.position += offset;
    }

    pub fn zoom(&mut self, amount: f64, center: Vector2<f64>) {
        let old_zoom = self.target.get_zoom();
        self.target.zoom_exponent = (self.target.zoom_exponent + amount)
            .clamp(self.min_zoom_exponent, self.max_zoom_exponent);
        let new_zoom = self.target.get_zoom();
        self.translate(center * (1.0 / old_zoom - 1.0 / new_zoom));
    }

    pub fn reset(&mut self) {
        self.target = self.default;
    }

    pub fn snap_to_target(&mut self) {
        self.current = self.target;
    }

    pub fn update(&mut self, dt: f64) {
        let f = (-dt / self.smooth_time).exp2();
        self.current.position = self.target.position * (1.0 - f) + self.current.position * f;
        let inv_zoom_old = 1.0 / self.current.get_zoom();
        let inv_zoom_target = 1.0 / self.target.get_zoom();
        self.current.zoom_exponent =
            (1.0 / (inv_zoom_target * (1.0 - f) + inv_zoom_old * f)).log2();
        /*
        Simply using an exponential approach for the zoom exponent does not
        work as it does not keep the "center point" of the zoom in fixed.
        // self.current.zoom_exponent =
        //     self.target.zoom_exponent * (1.0 - f) + self.current.zoom_exponent * f
        Instead, the inverse of the zoom itself is the thing that must do an
        exponential approach as can be seen by the following calculation:
        position: p = f(t)
        zoom: z
        view transform: v(x) = x / z + p
        for center c: v(c) should stay constant
        v(c) = c / z + p = c / z(0) + f(0) = c / z(t) + f(t)
        z(t) = c / (c / z(0) + f(0) - f(t))
        for f(t) = a * 2^-t + b * (1 - 2^-t) = a + (b - a) * (1 - 2^-t)
        z(t) = c / (c / z(0) + f(0) - f(t))
             = c / (c / z(0) + f(0) - a + (b - a) * ( 1 - 2^-t))
             = c / (c / z(0) + (a - b) * (1 - 2^-t))
             = 1 / (1 / z(0) + (1 - 2^-t) * (a - b) / c)
        1 / z(t) = 1 / z(0) + (1 - 2^-t) * (a - b) / c
        b - a is the amount by which the offset changes: center * (1.0 / old_zoom - 1.0 / new_zoom)
        b - a = c * (1 / z(0) - 1 / z(8))
        1 / z(t) = 1 / z(0) - (1 - 2^-t) * c * (1 / z(0) - 1 / z(8)) / c
                 = 1 / z(0) + (1 - 2^-t) * (1 / z(8) - 1 / z(0))
        => 1 / zoom is an exponential approach (not the zoom exponent itself!)
         */
    }
}

pub struct App {
    camera: Camera,
    // cursor position in absolute screen-space coordinates (pixels)
    cursor_pos: Vector2<f64>,
    keys: [bool; NUM_KEYS],
    mouse_buttons: [bool; NUM_MOUSE_BUTTONS],
    font: TtfFont,
    renderer: Renderer,
    pub method: i32,
    pub num_iterations: i32,
    pub num_samples: i32,
}

pub struct Renderer {
    quad: Vao,
    shader: ShaderProgram,
    window_size: Vector2<i32>,
}

const NUM_KEYS: usize = 512;
const NUM_MOUSE_BUTTONS: usize = 8;

const ARROW_SPEED: f64 = 30.0;
const WHEEL_TRANSLATE: f64 = 80.0;
const WHEEL_ZOOM: f64 = 0.6;
const ZOOM_SPEED: f64 = 0.1;

const KEYBOARD_DIRECTIONS: [(Key, Vector2<f64>); 4] = [
    (Key::H, Vector2 { x: -1.0, y: 0.0 }),
    (Key::J, Vector2 { x: 0.0, y: 1.0 }),
    (Key::K, Vector2 { x: 0.0, y: -1.0 }),
    (Key::L, Vector2 { x: 1.0, y: 0.0 }),
];

const KEYBOARD_ZOOM: [(Key, f64); 2] = [(Key::I, 1.0), (Key::O, -1.0)];

impl App {
    pub fn new(font: TtfFont) -> Result<Self, String> {
        Ok(Self {
            camera: Camera {
                default: Transform {
                    zoom_exponent: 7.5,
                    ..Default::default()
                },
                min_zoom_exponent: -8.0,
                max_zoom_exponent: 30.0,
                smooth_time: 0.03,
                ..Default::default()
            },
            cursor_pos: Vector2::zero(),
            keys: [false; NUM_KEYS],
            mouse_buttons: [false; NUM_MOUSE_BUTTONS],
            font,
            renderer: Renderer::new()?,
            method: 0,
            num_iterations: 3,
            num_samples: 10,
        })
    }

    pub fn init(&mut self, window: &PWindow) {
        self.set_default_camera(window);
        self.camera.reset();
        self.camera.snap_to_target();
    }

    pub fn update(&mut self, window: PWindow, dt: f64) -> PWindow {
        // dragging
        let cursor_old = self.cursor_pos;
        let cursor_new = window.get_cursor_pos().into();
        let zoom = self.camera.target.get_zoom();
        if self.mouse_buttons[MouseButton::Right as usize] {
            self.camera.translate((cursor_old - cursor_new) / zoom);
        }
        self.cursor_pos = cursor_new;
        // arrow movement
        for (key, direction) in KEYBOARD_DIRECTIONS {
            if self.keys[key as usize] {
                self.camera.translate(direction * ARROW_SPEED / zoom);
            }
        }
        // keyboard zoom
        let window_size = window.get_size().into();
        self.renderer.window_size = window_size;
        let center = window_size.map(|x| x as f64) / 2.0;
        for (key, direction) in KEYBOARD_ZOOM {
            if self.keys[key as usize] {
                self.camera.zoom(direction * ZOOM_SPEED, center);
            }
        }
        // camera update
        self.set_default_camera(&window);
        self.camera.update(dt);
        window
    }

    pub fn render(&self) -> Result<(), String> {
        self.renderer.render(self)
    }

    fn set_default_camera(&mut self, window: &PWindow) {
        let screen_size = window.get_size();
        let zoom = self.camera.default.get_zoom();
        // TODO: maybe set default zoom based on window size
        self.camera.default.position = -Vector2::from(screen_size) / (2.0 * zoom);
    }

    fn next_shape(&mut self) {
        self.method = 1 - self.method;
    }

    fn increase_iterations(&mut self, change: i32) {
        self.num_iterations += change;
        self.num_iterations = self.num_iterations.clamp(0, 20);
    }

    fn increase_samples(&mut self, change: i32) {
        self.num_samples += change;
        self.num_samples = self.num_samples.clamp(1, 20);
    }

    pub fn get_camera_matrix(&self) -> Matrix3<f32> {
        let transform = self.camera.current;
        let position = transform.position;
        let mut mat = Matrix3::<f64>::identity();
        mat.col2 -= Vector3::new(position.x, position.y, 0.0);
        mat *= transform.get_zoom();
        mat.col2.z = 1.0;
        mat.map(|x| x as f32)
    }

    pub fn key_pressed(&mut self, key: Key, mods: Modifiers) {
        let key_usize = key as usize;
        if key_usize < NUM_KEYS {
            self.keys[key_usize] = true;
        }
        match key {
            Key::Space => self.next_shape(),
            Key::Up => self.increase_iterations(1),
            Key::Down => self.increase_iterations(-1),
            Key::Left => self.increase_samples(-1),
            Key::Right => self.increase_samples(1),
            Key::R => self.camera.reset(),
            _ => {}
        }
    }

    pub fn key_released(&mut self, key: Key, mods: Modifiers) {
        let key_usize = key as usize;
        if key_usize < NUM_KEYS {
            self.keys[key_usize] = false;
        }
    }

    fn shift(&mut self, base_dir: Vector2<f64>) {
        self.camera
            .translate(base_dir / self.camera.current.get_zoom());
    }

    pub fn mouse_pressed(&mut self, button: MouseButton, mods: Modifiers) {
        let button_usize = button as usize;
        if button_usize < NUM_MOUSE_BUTTONS {
            self.mouse_buttons[button_usize] = true;
        }
    }

    pub fn mouse_released(&mut self, button: MouseButton, mods: Modifiers) {
        let button_usize = button as usize;
        if button_usize < NUM_MOUSE_BUTTONS {
            self.mouse_buttons[button_usize] = false;
        }
    }

    pub fn mouse_wheel(&mut self, dx: f64, dy: f64) {
        if self.keys[Key::LeftControl as usize] || self.keys[Key::RightControl as usize] {
            self.camera.zoom(dy * WHEEL_ZOOM, self.cursor_pos);
        } else if self.keys[Key::LeftShift as usize] || self.keys[Key::RightShift as usize] {
            self.shift(Vector2::new(-dy, -dx) * WHEEL_TRANSLATE);
        } else {
            self.shift(Vector2::new(-dx, -dy) * WHEEL_TRANSLATE);
        }
    }
}

impl Renderer {
    fn new() -> Result<Self, String> {
        let quad = Vao::create_quad()?;
        let shader = ShaderProgram::new(
            include_str!("../res/shaders/vertex.glsl"),
            include_str!("../res/shaders/fragment.glsl"),
        )?;
        Ok(Self {
            quad,
            shader,
            window_size: Vector2::new(1, 1),
        })
    }

    fn render(&self, app: &App) -> Result<(), String> {
        let window_size = self.window_size;
        unsafe {
            gl::Viewport(0, 0, window_size.x, window_size.y);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            let brightness: f32 = 0.05;
            gl::ClearColor(brightness, brightness, brightness, 1.0);
        }

        self.shader.start();
        // shader.load_uniform_1i("method", app.method)?;
        // shader.load_uniform_1i("numIterations", app.num_iterations)?;
        // shader.load_uniform_1i("numSamples", app.num_samples)?;
        self.shader
            .load_uniform_mat_3f("cameraMatrix", app.get_camera_matrix())?;
        self.shader
            .load_uniform_2f("screenSize", window_size.map(|x| x as f32).into())?;
        let text = "Hello, fonts!";
        let mut pos: Vector2<f32> = Vector2::new(-3.0, 0.0);
        let units_per_em = app.font.units_per_em as f32;
        for c in text.chars() {
            let glyph = app.font.get_glyph(c);
            let quad_size = match glyph.data {
                GlyphData::Simple { min, max, .. } => {
                    (min.map(|x| x as f32) - max.map(|x| x as f32)) / units_per_em
                }
                GlyphData::Compound => continue,
            };
            self.shader.load_uniform_2f("size", quad_size.into())?;
            self.shader.load_uniform_2f("position", pos.into())?;
            self.quad.render();
            pos.x += 0.6;
        }
        self.shader.stop();
        Ok(())
    }
}
