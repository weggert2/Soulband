//! The running game: everything the main loop needs between frames, and the work done each frame

use macroquad::text::Font;
use macroquad::{color, texture, window};
use soulband_core::game_state::GameState;

use crate::args::Options;
use crate::layout::Layout;
use crate::renderer::Renderer;
use crate::tileset::TILESET_PATH;
use crate::{controls, seed, ui};

/// The running game: loaded assets, game state, and settings that persist between frames
pub struct App {
    /// Command-line options (wizard mode, starting seed)
    options: Options,
    /// Draws the level and entities; owns the font and tileset
    renderer: Renderer,
    /// The game being played
    game_state: GameState,
}

impl App {
    /// Loads the tileset and starts a new game
    ///
    /// The seed comes from `--seed` if given, otherwise from the clock. Either way it's printed so
    /// the level can be reproduced with `--seed`.
    ///
    /// * `options` (`Options`) - Command-line options (wizard mode, starting seed)
    /// * `font` (`Font`) - Font for ASCII glyphs; already loaded because the loading screen uses it
    ///
    /// # Panics
    ///
    /// Panics if the tileset can't be read or decoded. The game can't run without it.
    pub fn new(options: Options, font: Font) -> Self {
        let tileset_bytes: Vec<u8> = std::fs::read(TILESET_PATH)
            .unwrap_or_else(|e| panic!("failed to read tileset {TILESET_PATH}: {e}"));
        let tileset = texture::Texture2D::from_file_with_format(&tileset_bytes, None);
        let renderer = Renderer::new(font, tileset);

        // TODO: The real workflow will be: load title screen, let people choose 'new' or 'load',
        // then generate or load the game.
        // TODO: The seed will be recorded in the save game file.
        let seed: u64 = options.seed.unwrap_or_else(seed::clock_seed);
        println!("Seed: {seed}");

        let game_state = GameState::new_game(seed);

        App {
            options,
            renderer,
            game_state,
        }
    }

    /// Runs one frame: handles input, then draws the map, the player, and the menu bar
    ///
    /// Doesn't present the frame; the caller does that with `window::next_frame().await`.
    pub fn frame(&mut self) {
        window::clear_background(color::BLACK);
        controls::handle_input(&mut self.game_state, self.options.wizard);

        let level = &self.game_state.level;
        let layout: Layout = Layout::fit(
            window::screen_width(),
            window::screen_height(),
            ui::build_menu_bar(&mut self.options.use_graphics, true),
            level.width,
            level.height,
        );

        // Level first, so the player is drawn on top of the map.
        self.renderer
            .draw_level(level, &layout, self.options.use_graphics);
        self.renderer.draw_entity(
            &self.game_state.player.entity,
            &layout,
            self.options.use_graphics,
        );

        if self.options.wizard {
            self.renderer.draw_grid(&layout, level.width, level.height);
        }

        // Paint egui last so the menu stays on top of the map.
        egui_macroquad::draw();
    }
}
