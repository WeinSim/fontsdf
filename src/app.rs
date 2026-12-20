use std::f64;

use glfw::{Key, Modifiers, MouseButton, PWindow};

use crate::math::vector::{Matrix3, Vector2, Vector3};

#[derive(Default)]
pub struct Transform {
    position: Vector2<f64>,
    default_position: Vector2<f64>,
    zoom_exponent: f64,
    default_zoom_exponent: f64,
    min_zoom_exponent: f64,
    max_zoom_exponent: f64,
}

impl Transform {
    pub fn translate(&mut self, offset: Vector2<f64>) {
        self.position += offset;
    }

    pub fn zoom_in(&mut self, amount: f64, center: Vector2<f64>) {
        // println!("{:#?}", center);
        // println!("old position: {:?}", self.position);
        let old_zoom = self.get_zoom();
        self.zoom_exponent =
            (self.zoom_exponent + amount).clamp(self.min_zoom_exponent, self.max_zoom_exponent);
        let new_zoom = self.get_zoom();
        self.position += center * (1.0 / old_zoom - 1.0 / new_zoom);
        // println!("new position: {:?}", self.position);
    }

    pub fn reset(&mut self) {
        self.position = self.default_position;
        self.zoom_exponent = self.default_zoom_exponent;
    }

    pub fn get_zoom(&self) -> f64 {
        self.zoom_exponent.exp()
    }

    pub fn get_default_zoom(&self) -> f64 {
        self.default_zoom_exponent.exp()
    }
}

pub struct App {
    pub shape_index: i32,
    camera: Transform,
    // cursor position in absolute screen-space coordinates (pixels)
    cursor_pos: Vector2<f64>,
    keys: [bool; NUM_KEYS],
    mouse_buttons: [bool; NUM_MOUSE_BUTTONS],
}

const NUM_KEYS: usize = 512;
const NUM_MOUSE_BUTTONS: usize = 8;

const ARROW_TRANSLATE: f64 = 20.0;
const WHEEL_TRANSLATE: f64 = 80.0;
const ZOOM_FACTOR: f64 = 0.6;

impl App {
    pub fn new() -> Self {
        Self {
            shape_index: 0,
            camera: Transform {
                default_zoom_exponent: 6.0,
                min_zoom_exponent: -5.0,
                max_zoom_exponent: 20.0,
                ..Default::default()
            },
            cursor_pos: Vector2::zero(),
            keys: [false; NUM_KEYS],
            mouse_buttons: [false; NUM_MOUSE_BUTTONS],
        }
    }

    pub fn update(&mut self, window: PWindow) -> PWindow {
        let cursor_old = self.cursor_pos;
        let screen_size = window.get_size();
        self.camera.default_position =
            -Vector2::from(screen_size) / (2.0 * self.camera.get_default_zoom());
        let cursor_new = window.get_cursor_pos().into();
        // let cursor_new = Vector2::new(
        //     cursor_new.x / screen_size.0 as f64,
        //     cursor_new.y / screen_size.1 as f64,
        // ) * 2.0
        //     - Vector2::new(1.0, 1.0);
        if self.mouse_buttons[MouseButton::Right as usize] {
            self.camera.position -= (cursor_new - cursor_old) / self.camera.get_zoom();
        }
        self.cursor_pos = cursor_new;
        window
    }

    fn next_method(&mut self) {
        self.shape_index = 1 - self.shape_index;
    }

    pub fn get_view_matrix(&self) -> Matrix3<f32> {
        let offset = self.camera.position;
        let mut mat = Matrix3::<f64>::identity();
        mat /= self.camera.get_zoom();
        mat.col2 += Vector3::new(offset.x, offset.y, 0.0);
        mat.map(|x| x as f32)
    }

    pub fn key_pressed(&mut self, key: Key, mods: Modifiers) {
        let key_usize = key as usize;
        if key_usize < NUM_KEYS {
            self.keys[key_usize] = true;
        }
        match key {
            Key::Space => self.next_method(),
            Key::Up => self.shift(Vector2::new(0.0, -1.0) * ARROW_TRANSLATE),
            Key::Down => self.shift(Vector2::new(0.0, 1.0) * ARROW_TRANSLATE),
            Key::Left => self.shift(Vector2::new(-1.0, 0.0) * ARROW_TRANSLATE),
            Key::Right => self.shift(Vector2::new(1.0, 0.0) * ARROW_TRANSLATE),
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
        self.camera.translate(base_dir / self.camera.get_zoom());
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
            self.camera.zoom_in(dy * ZOOM_FACTOR, self.cursor_pos);
        } else if self.keys[Key::LeftShift as usize] || self.keys[Key::RightShift as usize] {
            self.shift(Vector2::new(-dy, dx) * WHEEL_TRANSLATE);
        } else {
            self.shift(Vector2::new(dx, -dy) * WHEEL_TRANSLATE);
        }
    }
}
