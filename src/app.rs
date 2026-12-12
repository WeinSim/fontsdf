use glfw::{Key, Modifiers, MouseButton};

#[derive(Default)]
pub struct App {
    pub method: i32,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    fn next_method(&mut self) {
        self.method = 1 - self.method;
    }

    pub fn key_pressed(&mut self, key: Key) {
        match key {
            Key::Space => self.next_method(),
            _ => {}
        }
    }

    pub fn mouse_pressed(&mut self, button: MouseButton, mods: Modifiers) {
    }

    pub fn mouse_released(&mut self, button: MouseButton, mods: Modifiers) {
    }
}
