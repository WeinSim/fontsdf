use std::fs;
use std::process::ExitCode;

use glfw::{
    self, Action, Context, Glfw, GlfwReceiver, Key, OpenGlProfileHint, PWindow, Window,
    WindowEvent, WindowHint,
};

mod app;
mod math;
mod rendering;
mod ttf;

use crate::app::App;
use crate::rendering::shaders::ShaderProgram;
use crate::rendering::vao::Vao;
use crate::ttf::font::TtfFont;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

const KEY_MAP: &[(Key, Key)] = &[
    (Key::CapsLock, Key::Escape),
    (Key::Y, Key::Z),
    (Key::RightBracket, Key::KpAdd),
];

fn main() -> ExitCode {
    // match run_app("FontSDF") {
    match run_ttf() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            println!("{}", msg);
            ExitCode::FAILURE
        }
    }
}

fn run_ttf() -> Result<(), String> {
    let font_names = ["JetBrainsMono", "FreeMono", "UbuntuSansMono"];
    for font_name in font_names {
        println!("{font_name}");
        let path = format!("res/fonts/{0}/{0}.ttf", font_name);
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        let font = TtfFont::parse(&bytes)?;
        println!();
    }
    Ok(())
}

fn run_app(title: &str) -> Result<(), String> {
    let (mut glfw, mut window, events) = create_window(title)?;
    let mut app = App::new();
    app.init(&window);
    let quad = Vao::create_quad()?;
    let shader = ShaderProgram::new(
        include_str!("../res/shaders/vertex.glsl"),
        include_str!("../res/shaders/fragment.glsl"),
    )?;
    // main loop
    let mut last_update_time = glfw.get_time();
    while !window.should_close() {
        // handle events
        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            glfw_handle_event(&mut window, event, &mut app);
        }
        // app update
        let time_now = glfw.get_time();
        window = app.update(window, time_now - last_update_time);
        last_update_time = time_now;
        // render
        let window_size = window.get_framebuffer_size();
        unsafe {
            gl::Viewport(0, 0, window_size.0, window_size.1);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
        }
        shader.start();
        shader.load_uniform_1i("method", app.shape_index)?;
        shader.load_uniform_1i("numIterations", app.num_iterations)?;
        shader.load_uniform_1i("numSamples", app.num_samples)?;
        shader.load_uniform_mat_3f("viewMatrix", app.get_view_matrix())?;
        shader.load_uniform_2f("screenSize", (window_size.0 as f32, window_size.1 as f32))?;
        quad.render();
        shader.stop();
        window.swap_buffers();
    }
    Ok(())
}

fn create_window(title: &str) -> Result<(Glfw, PWindow, GlfwReceiver<(f64, WindowEvent)>), String> {
    let mut glfw = glfw::init(glfw::fail_on_errors).expect("GLFW: Failed on init.");
    // create window
    glfw.window_hint(WindowHint::ContextVersion(4, 6));
    glfw.window_hint(WindowHint::OpenGlProfile(OpenGlProfileHint::Core));
    glfw.window_hint(WindowHint::OpenGlForwardCompat(true));
    glfw.window_hint(WindowHint::Resizable(true));
    glfw.window_hint(WindowHint::Maximized(true));
    glfw.window_hint(WindowHint::Decorated(false));
    // unfortunately, fullscreen on wayland is kind of broken because the fullscreen window
    // disappears as soon as another window is focused.
    // search for left-most monitor
    let (mut window, events) = glfw
        // .with_connected_monitors(|glfw, ms| {
        //     let monitor = ms
        //         .iter()
        //         .reduce(|m1, m2| {
        //             if m1.get_pos().0 < m2.get_pos().0 {
        //                 m1
        //             } else {
        //                 m2
        //             }
        //         })
        //         .unwrap();
        //     glfw.create_window(WIDTH, HEIGHT, title, glfw::WindowMode::FullScreen(monitor))
        // })
        .create_window(WIDTH, HEIGHT, title, glfw::WindowMode::Windowed)
        .expect("GLFW: Failed on window creation.");
    window.make_current();
    // window.set_key_polling(true);
    window.set_all_polling(true);
    // init opengl
    gl::load_with(|s| {
        window
            .get_proc_address(s)
            .map_or(std::ptr::null(), |p| p as *const _)
    });
    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));
    Ok((glfw, window, events))
}

fn glfw_handle_event(window: &mut Window, event: WindowEvent, app: &mut App) {
    match event {
        WindowEvent::Key(key, _, action, mods) => {
            let key = correct_glfw_key(key);
            match action {
                Action::Press | Action::Repeat => {
                    match key {
                        Key::Escape => window.set_should_close(true),
                        _ => {}
                    }
                    app.key_pressed(key, mods);
                }
                Action::Release => app.key_released(key, mods),
            }
        }
        WindowEvent::MouseButton(button, action, mods) => match action {
            Action::Press | Action::Repeat => app.mouse_pressed(button, mods),
            Action::Release => app.mouse_released(button, mods),
        },
        WindowEvent::Scroll(dx, dy) => app.mouse_wheel(dx, dy),
        _ => {}
    }
    // println!("{event:?}");
}

fn correct_glfw_key(key: Key) -> Key {
    for (k1, k2) in KEY_MAP {
        if *k1 == key {
            return *k2;
        }
        if *k2 == key {
            return *k1;
        }
    }
    key
}
