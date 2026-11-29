//! The running game: everything the main loop needs between frames, and the work done each frame
//!
//! A frame runs in a fixed order (`App::frame`):
//!
//! 1. `Screen::read` takes one snapshot of the window and mouse, so every later step works from
//!    the same numbers.
//! 2. Game keys are handled, unless egui owns the keyboard. They come before the egui pass so the
//!    UI and the map both show the game after this frame's moves.
//! 3. `run_ui` runs the frame's one egui pass (`show_ui`), then settles egui's keyboard focus.
//! 4. `apply` carries out what the UI asked for.
//! 5. `map_click` handles a click on the map, unless egui wanted the pointer.
//! 6. `draw` draws the map and entities, then paints egui on top.
//!
//! `show_ui` reads the game without changing it and gets the window and mouse from `Screen`
//! rather than from macroquad, so tests can run it on an egui context without a window.
//!
//! # Rules
//!
//! - `hover_finds_monster_on_any_tile`          The examine panel shows the monster under the
//!                                              mouse, on any tile of its footprint, unless egui
//!                                              wants the pointer.
//! - `click_that_closes_a_menu_misses_the_map`  A click while a menu is open belongs to egui (it
//!                                              closes the menu) and doesn't reach the map, even if
//!                                              it lands on the map; the next one does.

use egui_macroquad::egui;
use macroquad::input::{self, MouseButton};
use macroquad::text::Font;
use macroquad::{color, window};
use soulband_core::describe;
use soulband_core::game_state::GameState;
use soulband_core::level::Level;

use crate::args::Options;
use crate::layout::Layout;
use crate::renderer::Renderer;
use crate::ui::UiAction;
use crate::wizard::{self, WizardState};
use crate::{controls, seed, ui};

/// The running game: loaded assets, game state, and settings that persist between frames
pub struct App {
    /// Draws the level and entities; owns the font and tileset
    renderer: Renderer,
    /// The game being played
    game_state: GameState,
    /// The wizard window's settings; `None` outside wizard mode (`--wizard`)
    wizard: Option<WizardState>,
    /// Draw with the tileset (true) or ASCII glyphs (false); toggled from the Options menu
    use_graphics: bool,
    /// Whether egui owns the keyboard: a text field kept keyboard focus after the last pass.
    /// Game keys are skipped while it does, so typing into the field doesn't also play the game.
    egui_owns_keyboard: bool,
}

/// The window and mouse this frame, read once from macroquad
#[derive(Clone, Copy, PartialEq, Debug)]
struct Screen {
    /// Window width in screen units (the default camera's units)
    width: f32,
    /// Window height in screen units
    height: f32,
    /// Physical pixels per screen unit (1 unless the window is high-DPI)
    dpi_scale: f32,
    /// Mouse position in screen units
    mouse: (f32, f32),
    /// Whether the left mouse button went down this frame
    clicked: bool,
}

impl Screen {
    /// Reads this frame's window size, DPI scale and mouse from macroquad
    fn read() -> Screen {
        Screen {
            width: window::screen_width(),
            height: window::screen_height(),
            dpi_scale: macroquad::miniquad::window::dpi_scale(),
            mouse: input::mouse_position(),
            clicked: input::is_mouse_button_pressed(MouseButton::Left),
        }
    }

    /// Returns where the map goes this frame: the whole level, fitted below the menu bar
    ///
    /// * `menu_h` (`f32`) - Menu bar height in whole screen pixels
    /// * `level` (`&Level`) - The level (for its size in tiles)
    fn map_layout(&self, menu_h: f32, level: &Level) -> Layout {
        Layout::fit(self.width, self.height, menu_h, level.width, level.height)
    }
}

/// What the UI produced this frame
///
/// Whether egui owns the keyboard isn't here: that is only settled after the pass has ended (see
/// `App::run_ui`), and is kept on the App for the next frame's keys.
#[derive(Clone, PartialEq, Debug)]
struct FrameUi {
    /// What the menus and windows asked for, applied after the pass
    actions: Vec<UiAction>,
    /// Menu bar height in whole screen pixels; the map is laid out below it
    menu_h: f32,
    /// Whether egui wants the pointer: it is over a window or menu, or a menu was open when the
    /// frame began (so this frame's click is the one that closes it)
    wants_pointer: bool,
}

/// Returns the monster under the mouse, if the mouse is over the map and egui doesn't want it
///
/// * `game` (`&GameState`) - The game
/// * `layout` (`&Layout`) - This frame's map layout
/// * `mouse` (`(f32, f32)`) - Mouse position in screen units
/// * `ui_wants_pointer` (`bool`) - Whether egui wants the pointer (see `FrameUi`)
fn hovered_monster(
    game: &GameState,
    layout: &Layout,
    mouse: (f32, f32),
    ui_wants_pointer: bool,
) -> Option<hecs::Entity> {
    if ui_wants_pointer {
        return None;
    }
    layout
        .screen_to_tile(mouse.0, mouse.1)
        .and_then(|tile| game.monster_at(tile))
}

/// Lays out this frame's UI and returns what it produced; reads the game but never changes it
///
/// The menu bar comes first because the map layout needs its height, and the examine panel needs
/// the layout to know which tile the mouse is over. Windows come before the pointer check, so a
/// pointer over any of them stops the map hover.
///
/// * `egui_ctx` (`&egui::Context`) - The frame's egui context, before anything is laid out
/// * `screen` (`&Screen`) - This frame's window and mouse
/// * `game` (`&GameState`) - The game, for the wizard window and the examine panel
/// * `wizard` (`Option<&mut WizardState>`) - The wizard window's settings; `None` outside wizard
///   mode
/// * `use_graphics` (`bool`) - Whether the tileset is in use (for the Options menu)
fn show_ui(
    egui_ctx: &egui::Context,
    screen: &Screen,
    game: &GameState,
    wizard: Option<&mut WizardState>,
    use_graphics: bool,
) -> FrameUi {
    // Asked before anything is laid out: a click outside an open menu closes it during the pass.
    let popup_was_open = ui::popup_was_open(egui_ctx);
    let wizard_mode = wizard.is_some();

    let menu = ui::menu_bar(
        egui_ctx,
        use_graphics,
        wizard.as_ref().map(|state| state.open),
        screen.dpi_scale,
    );
    let layout = screen.map_layout(menu.height, &game.level);
    let mut actions = menu.actions;
    if let Some(state) = wizard.filter(|state| state.open) {
        let wizard_actions = wizard::window(egui_ctx, state, game);
        actions.extend(wizard_actions.into_iter().map(UiAction::Wizard));
    }

    let wants_pointer = popup_was_open || ui::pointer_over_ui(egui_ctx);
    if let Some(monster) = hovered_monster(game, &layout, screen.mouse, wants_pointer) {
        if let Some(description) =
            describe::describe_monster(&game.world, game.bestiary, monster, wizard_mode)
        {
            ui::examine_panel(egui_ctx, &description);
        }
    }

    FrameUi {
        actions,
        menu_h: menu.height,
        wants_pointer,
    }
}

impl App {
    /// Sets egui up and starts a new game
    ///
    /// The seed comes from `--seed` if given, otherwise from the clock. Either way it's printed so
    /// the level can be reproduced with `--seed`.
    ///
    /// * `options` (`Options`) - Command-line options (wizard mode, starting seed)
    /// * `font` (`Font`) - Font for ASCII glyphs; already loaded because the loading screen uses it
    pub fn new(options: Options, font: Font) -> Self {
        // Once, before the first pass: fonts, theme and one pass per frame.
        egui_macroquad::cfg(ui::configure);

        // TODO: The real workflow will be: load title screen, let people choose 'new' or 'load',
        // then generate or load the game.
        // TODO: The seed will be recorded in the save game file.
        let seed: u64 = options.seed.unwrap_or_else(seed::clock_seed);
        println!("Seed: {seed}");

        App {
            renderer: Renderer::new(font),
            game_state: GameState::new_game(seed),
            wizard: options.wizard.then(WizardState::default),
            use_graphics: false,
            egui_owns_keyboard: false,
        }
    }

    /// Runs one frame: handles keys, runs the UI, applies what it asked for and any map click,
    /// then draws
    ///
    /// Doesn't present the frame; the caller does that with `window::next_frame().await`.
    pub fn frame(&mut self) {
        let screen = Screen::read();
        if !self.egui_owns_keyboard {
            let keys = controls::pressed_keys();
            controls::handle_keys(&mut self.game_state, self.wizard.is_some(), &keys);
        }

        let frame_ui = self.run_ui(&screen);
        let layout = screen.map_layout(frame_ui.menu_h, &self.game_state.level);
        self.apply(&frame_ui.actions);
        // egui gets clicks over its windows and menus, and the click that closes an open menu.
        if screen.clicked && !frame_ui.wants_pointer {
            self.map_click(&layout, screen.mouse);
        }
        self.draw(&layout);
    }

    /// Runs the frame's egui pass (`show_ui`) and returns what the UI produced
    ///
    /// All egui layout happens in this one pass: egui-macroquad paints only the last pass of a
    /// frame, so a second `egui_macroquad::ui` call would erase the first. After the pass it
    /// settles egui's keyboard focus and records whether egui owns the keyboard; that waits until
    /// the pass has ended so focus egui moves at the very end of the pass is settled too.
    ///
    /// * `screen` (`&Screen`) - This frame's window and mouse
    fn run_ui(&mut self, screen: &Screen) -> FrameUi {
        let mut frame_ui = None;
        let game = &self.game_state;
        let mut wizard = self.wizard.as_mut();
        let use_graphics = self.use_graphics;
        egui_macroquad::ui(|egui_ctx| {
            let wizard = wizard.as_deref_mut();
            frame_ui = Some(show_ui(egui_ctx, screen, game, wizard, use_graphics));
        });
        egui_macroquad::cfg(|egui_ctx| {
            self.egui_owns_keyboard = ui::settle_keyboard_focus(egui_ctx);
        });
        frame_ui.expect("egui_macroquad::ui runs its closure every frame")
    }

    /// Carries out what the UI asked for this frame, in order
    ///
    /// * `actions` (`&[UiAction]`) - This frame's actions, from `FrameUi`
    fn apply(&mut self, actions: &[UiAction]) {
        for &action in actions {
            match action {
                // There is nothing to save yet, so exiting straight away loses nothing.
                UiAction::Quit => std::process::exit(0),
                UiAction::ToggleGraphics => self.use_graphics = !self.use_graphics,
                UiAction::ToggleWizardWindow => {
                    // The Wizard menu only exists in wizard mode, so there is always a state.
                    if let Some(state) = &mut self.wizard {
                        state.open = !state.open;
                    }
                }
                UiAction::Wizard(action) => wizard::apply(action, &mut self.game_state),
            }
        }
    }

    /// Handles a left click at `mouse`: finds the map tile under it and, in wizard mode, does
    /// what the wizard window's click mode says
    ///
    /// Clicks off the map do nothing. Clicks meant for egui never get here (see `frame`).
    ///
    /// * `layout` (`&Layout`) - This frame's map layout
    /// * `mouse` (`(f32, f32)`) - Where the click was, in screen units
    fn map_click(&mut self, layout: &Layout, mouse: (f32, f32)) {
        let Some(tile) = layout.screen_to_tile(mouse.0, mouse.1) else {
            return;
        };
        if let Some(state) = &self.wizard {
            wizard::click(state, &mut self.game_state, tile);
        }
    }

    /// Draws the frame: the level, the entities on it, the wizard grid, then egui on top
    ///
    /// * `layout` (`&Layout`) - This frame's map layout
    fn draw(&mut self, layout: &Layout) {
        window::clear_background(color::BLACK);

        // Level first, so entities are drawn on top of the map.
        let level = &self.game_state.level;
        self.renderer.draw_level(level, layout, self.use_graphics);
        self.renderer
            .draw_entities(&self.game_state.world, layout, self.use_graphics);
        if self.wizard.is_some() {
            self.renderer.draw_grid(layout, level.width, level.height);
        }

        // Paint egui last so the menu stays on top of the map.
        egui_macroquad::draw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::{run_frame, SCREEN};
    use soulband_core::pos::Pos;

    /// Grendel (2x2) is found from the middle of each of his four tiles, not from beside him,
    /// and not at all while egui wants the pointer
    #[test]
    fn hover_finds_monster_on_any_tile() {
        let mut game = GameState::new_game(8);
        game.clear_monsters();
        let grendel = game.bestiary.id("grendel").unwrap();
        // The first spot with room, scanning row by row (the same every run).
        let spot = game
            .level
            .positions()
            .find(|&p| game.wizard_place_monster(grendel, p).is_ok())
            .expect("a generated level has room for a 2x2 monster");
        let monster = game.monster_at(spot).unwrap();
        let layout = Layout::fit(1600.0, 900.0, 24.0, game.level.width, game.level.height);
        let middle_of = |tile: Pos| {
            let (x, y) = layout.tile_to_screen(tile);
            (x + layout.tile_size / 2.0, y + layout.tile_size / 2.0)
        };
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let tile = Pos::new(spot.x + dx, spot.y + dy);
            assert_eq!(
                hovered_monster(&game, &layout, middle_of(tile), false),
                Some(monster)
            );
            assert_eq!(hovered_monster(&game, &layout, middle_of(tile), true), None);
        }
        let beside = Pos::new(spot.x + 2, spot.y);
        assert_eq!(
            hovered_monster(&game, &layout, middle_of(beside), false),
            None
        );
    }

    #[test]
    fn click_that_closes_a_menu_misses_the_map() {
        let game = GameState::new_game(8);
        let egui_ctx = egui::Context::default();
        ui::configure(&egui_ctx);
        // One frame with the pointer at `at`, pressing (Some(true)) or releasing (Some(false))
        // the left button, or neither.
        let frame = |at: egui::Pos2, button: Option<bool>| {
            let mut events = vec![egui::Event::PointerMoved(at)];
            if let Some(pressed) = button {
                events.push(egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let screen = Screen {
                width: SCREEN.x,
                height: SCREEN.y,
                dpi_scale: 1.0,
                mouse: (at.x, at.y),
                clicked: button == Some(true),
            };
            let mut frame_ui = None;
            run_frame(&egui_ctx, events, |egui_ctx| {
                frame_ui = Some(show_ui(egui_ctx, &screen, &game, None, false));
            });
            frame_ui.unwrap()
        };
        // A click is a press, then a release a frame later; returns the press frame's result.
        let click = |at: egui::Pos2| {
            let pressed = frame(at, Some(true));
            frame(at, Some(false));
            pressed
        };
        // "File" is the first entry in the menu bar, at the top left.
        let file_menu = egui::pos2(20.0, 10.0);
        let on_map = egui::pos2(SCREEN.x / 2.0, SCREEN.y / 2.0);

        frame(on_map, None);
        assert!(
            !click(on_map).wants_pointer,
            "with no menu open, a click is the map's"
        );
        click(file_menu);
        frame(on_map, None);
        assert!(ui::popup_was_open(&egui_ctx), "the File menu is open");
        assert!(
            click(on_map).wants_pointer,
            "the click that closes the menu is egui's"
        );
        assert!(!ui::popup_was_open(&egui_ctx), "the File menu is closed");
        assert!(
            !click(on_map).wants_pointer,
            "the next click is the map's again"
        );
    }
}
