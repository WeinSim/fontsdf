use std::f64;

use glfw::{Key, Modifiers, MouseButton, PWindow};

use crate::math::vector::{Matrix3, Vector2};

#[derive(Default)]
pub struct Transform {
    offset: Vector2<f64>,
    zoom_exponent: f64,
}

impl Transform {
    pub fn translate(&mut self, offset: Vector2<f64>) {
        self.offset += offset * self.get_zoom();
    }

    pub fn zoom_in(&mut self, amount: f64) {
        self.zoom_exponent += amount;
    }

    pub fn reset(&mut self) {
        self.offset = Vector2::default();
        self.zoom_exponent = 0.0;
    }

    pub fn get_zoom(&self) -> f64 {
        self.zoom_exponent.exp()
    }
}

#[derive(Default)]
pub struct App {
    pub shape_index: i32,
    world_transform: Transform,
    cursor_pos: Vector2<f64>,
}

const TRANSLATE_AMOUNT: f64 = 0.05;

impl App {

    pub fn update(&mut self, window: PWindow) -> PWindow {
        let cursor_old: Vector2<f64> = window.get_cursor_pos().into();
        // TODO: mouse draggin
        self.cursor_pos = cursor_old;
        let mut f: f64 = 7.0;
        f %= 2.0;
        window
    }

    fn next_method(&mut self) {
        self.shape_index = 1 - self.shape_index;
    }

    pub fn get_inv_model_matrix(&self) -> Matrix3<f32> {
        Matrix3::<f32>::identity()
    }

    pub fn key_pressed(&mut self, key: Key, mods: Modifiers) {
        match key {
            Key::Space => self.next_method(),
            Key::Up => self
                .world_transform
                .translate(Vector2::new(0.0, TRANSLATE_AMOUNT)),
            Key::Down => self
                .world_transform
                .translate(Vector2::new(0.0, -TRANSLATE_AMOUNT)),
            Key::Left => self
                .world_transform
                .translate(Vector2::new(TRANSLATE_AMOUNT, 0.0)),
            Key::Right => self
                .world_transform
                .translate(Vector2::new(-TRANSLATE_AMOUNT, -0.0)),
            Key::R => self.world_transform.reset(),
            _ => {}
        }
    }

    pub fn mouse_pressed(&mut self, button: MouseButton, mods: Modifiers) {
        match button {
            _ => {}
        }
    }

    pub fn mouse_released(&mut self, button: MouseButton, mods: Modifiers) {}

    pub fn mouse_wheel(&mut self, dx: f64, dy: f64) {
        self.world_transform.zoom_in(dy);
    }
}
