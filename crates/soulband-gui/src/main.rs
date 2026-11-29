//! The game binary: parses the command line, opens the window and runs the main loop
//!
//! Each loop turn runs one `App::frame` and then presents it. The game logic lives in
//! `soulband-core`; this crate only turns it into pixels and turns input into game actions.

use clap::Parser;
use macroquad::{input, text, window};

mod app;
mod args;
mod controls;
mod layout;
mod renderer;
mod seed;
mod tileset;
// mod tile;
mod ui;
mod wizard;

/// Default (starting) window width in pixels; the window is resizable
const DEFAULT_WINDOW_WIDTH: i32 = 1600;
/// Default (starting) window height in pixels; the window is resizable
const DEFAULT_WINDOW_HEIGHT: i32 = 900;

/// Builds the window configuration: titled "Soulband", `DEFAULT_WINDOW_WIDTH` x
/// `DEFAULT_WINDOW_HEIGHT`, and resizable
fn window_conf() -> window::Conf {
    window::Conf {
        window_title: "Soulband".to_owned(),
        window_width: DEFAULT_WINDOW_WIDTH,
        window_height: DEFAULT_WINDOW_HEIGHT,
        window_resizable: true,
        ..Default::default()
    }
}

/// Entry point: parses the command line, then opens the window and runs the game
fn main() {
    let options = args::Options::parse();

    macroquad::Window::from_config(window_conf(), async move {
        input::show_mouse(true);
        input::set_cursor_grab(false);

        // The loading screen needs the font, and must be presented (one `next_frame`) before
        // `App::new` generates the first level, so it's on screen while that runs.
        let font: text::Font = load_font();
        ui::draw_loading_screen(&font);
        window::next_frame().await;

        let mut app = app::App::new(options, font);
        loop {
            app.frame();
            window::next_frame().await;
        }
    });
}

/// Loads the JetBrains Mono font embedded in the binary
///
/// The path is relative to this crate (crates/soulband-gui), so it steps up to the shared
/// assets/ folder at the workspace root.
///
/// # Panics
///
/// Panics if the embedded font data can't be parsed, which would be a broken build.
fn load_font() -> text::Font {
    text::load_ttf_font_from_bytes(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/fonts/ttf/JetBrainsMono-Regular.ttf"
    )))
    .expect("Failed to load font")
}
