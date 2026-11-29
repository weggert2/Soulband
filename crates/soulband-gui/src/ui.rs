//! egui layout: the loading screen, the menu bar and the examine panel, and the egui setup
//!
//! Everything egui draws in a frame is laid out in one pass (see `App::run_ui`); egui-macroquad
//! paints only the last pass of a frame, so a second `egui_macroquad::ui` call would erase the
//! first. Nothing here changes the game: menu items report what was asked for as `UiAction`s,
//! which the App applies after the pass.
//!
//! egui sees every key the game sees. Left alone, Tab would move egui's keyboard focus onto a
//! button and a later Enter would press it, so after each pass `settle_keyboard_focus` takes the
//! focus back from anything but a text field. While a text field has it, the game skips its keys.
//!
//! # Rules
//!
//! - `configure_allows_one_pass`             After `configure`, egui runs the UI code once per
//!                                           frame, even when the code asks egui to throw the pass
//!                                           away and lay it out again.
//! - `menu_height_is_whole_pixels`           The menu bar's height is rounded up to whole screen
//!                                           pixels at any DPI scale, so the map below it starts on
//!                                           a whole pixel and never under the bar.
//! - `examine_panel_does_not_block_the_map`  The pointer counts as over the UI above an egui
//!                                           window, but not above the examine panel or the bare
//!                                           map.
//! - `examine_title_names_the_tier`          The examine panel's title marks a unique, with its
//!                                           tier when it has one: "Azog the Defiler (unique orc
//!                                           warlord)", "Grendel (unique)".
//! - `only_text_fields_keep_keyboard_focus`  After the pass a focused text field keeps egui's
//!                                           keyboard focus (egui owns the keyboard); any other
//!                                           focused widget loses it, so the game keeps the keys.

use std::num::NonZeroUsize;

use egui_macroquad::egui;
use macroquad::text::Font;
use macroquad::{color, text, window};
use soulband_core::describe::MonsterDescription;

use crate::wizard::WizardAction;

/// Something the UI asks for during the egui pass, applied by the App after it
///
/// The pass only reads the game. Every change it asks for comes back as one of these, so the game
/// changes in one place, after the UI has been laid out from one consistent state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UiAction {
    /// Exit the game (File > Quit)
    Quit,
    /// Switch between ASCII glyphs and the tileset (Options > Use Graphics)
    ToggleGraphics,
    /// Show or hide the wizard window (Wizard > Wizard window, wizard mode only)
    ToggleWizardWindow,
    /// Something the wizard window asked for
    Wizard(WizardAction),
}

/// What the menu bar produced this frame
#[derive(Clone, PartialEq, Debug)]
pub struct MenuBar {
    /// Height of the bar in screen units, rounded up to a whole pixel
    pub height: f32,
    /// What its menu items asked for this frame
    pub actions: Vec<UiAction>,
}

/// Sets egui up for the game: JetBrains Mono fonts, the dark theme, and one pass per frame
///
/// Call it once at startup, before the first pass. `set_fonts` rebuilds egui's font atlas, so
/// calling this every frame would redo that work for nothing.
///
/// * `egui_ctx` (`&egui::Context`) - The egui context to configure
pub fn configure(egui_ctx: &egui::Context) {
    egui_ctx.set_fonts(font_definitions());
    // The map is drawn on black, so pin the dark theme instead of following the system's.
    egui_ctx.set_theme(egui::Theme::Dark);
    // egui may otherwise run the UI code twice in a frame to redo a layout it threw away (e.g.
    // when a window first appears). The UI code is written to run once a frame: it collects this
    // frame's actions and edits the wizard window's settings.
    egui_ctx.options_mut(|options| options.max_passes = NonZeroUsize::MIN);
}

/// Returns egui's font setup with JetBrains Mono first for both proportional and monospace text
fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "jetbrains".to_owned(),
        egui::FontData::from_static(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/ttf/JetBrainsMono-Regular.ttf"
        )))
        .into(),
    );
    // First in each family, so egui's default fonts are only used for glyphs it lacks.
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "jetbrains".to_owned());
    }
    fonts
}

/// Draws a centered loading screen with "Loading..." text
///
/// * `font` (`&Font`) - The font to use for rendering the loading text
pub fn draw_loading_screen(font: &Font) {
    window::clear_background(color::BLACK);

    let loading_text = "Loading...";
    let text_size = 40.0;
    let text_dims = text::measure_text(loading_text, Some(font), text_size as u16, 1.0);

    text::draw_text_ex(
        loading_text,
        (window::screen_width() - text_dims.width) / 2.0,
        window::screen_height() / 2.0,
        text::TextParams {
            font: Some(font),
            font_size: text_size as u16,
            color: color::WHITE,
            ..Default::default()
        },
    );
}

/// Lays out this frame's top menu bar (File, Options, and Wizard in wizard mode)
///
/// Call it inside the frame's single egui pass, before anything that needs the map layout: the
/// returned height is this frame's, so the map can be fitted below it. The pass is painted later
/// by `egui_macroquad::draw()`, on top of the map.
///
/// The height is in macroquad screen units (the units of `screen_width()` and the default
/// camera): egui points * `pixels_per_point` gives physical pixels, and dividing by the window's
/// DPI scale gives screen units. With the default `high_dpi: false` the DPI scale is 1. It is
/// rounded up so the map starts on a whole pixel below the bar's last, partly covered, row.
///
/// The File menu's Save and Load are placeholders until there is a save system.
///
/// * `egui_ctx` (`&egui::Context`) - The frame's egui context
/// * `use_graphics` (`bool`) - Whether the tileset is in use (shown as a check mark)
/// * `wizard_window` (`Option<bool>`) - Whether the wizard window is open; `None` outside wizard
///   mode, which hides the Wizard menu
/// * `dpi_scale` (`f32`) - The window's DPI scale: physical pixels per screen unit
pub fn menu_bar(
    egui_ctx: &egui::Context,
    use_graphics: bool,
    wizard_window: Option<bool>,
    dpi_scale: f32,
) -> MenuBar {
    let mut actions = Vec::new();
    let check_mark = |on: bool| if on { "✓ " } else { "  " };
    let panel_response = egui::TopBottomPanel::top("menu_bar").show(egui_ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("Save").clicked() {
                    // TODO: Implement save functionality
                    ui.close_menu();
                }
                if ui.button("Load").clicked() {
                    // TODO: Implement load functionality
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Quit").clicked() {
                    actions.push(UiAction::Quit);
                    ui.close_menu();
                }
            });
            ui.menu_button("Options", |ui| {
                // Stays open after a click, so the check mark can be seen to change.
                let label = format!("{}Use Graphics", check_mark(use_graphics));
                if ui.button(label).clicked() {
                    actions.push(UiAction::ToggleGraphics);
                }
            });
            if let Some(open) = wizard_window {
                ui.menu_button("Wizard", |ui| {
                    let label = format!("{}Wizard window", check_mark(open));
                    if ui.button(label).clicked() {
                        actions.push(UiAction::ToggleWizardWindow);
                        ui.close_menu();
                    }
                });
            }
        });
    });

    // The panel's rect spans the whole bar (including its frame), in egui points.
    let points = panel_response.response.rect.height();
    MenuBar {
        height: (points * egui_ctx.pixels_per_point() / dpi_scale).ceil(),
        actions,
    }
}

/// Returns true if a menu or popup was showing at the end of the last frame
///
/// Call it first in the pass, before anything is laid out. A click outside an open menu closes
/// the menu during the pass, and after that nothing shows the click was meant for egui, so the
/// App asks this first and keeps the click off the map. Menus, combo boxes and modals are all on
/// egui's foreground layer, so any foreground area still listed as visible counts (nothing has
/// been shown yet this pass, so the list is last frame's).
///
/// * `egui_ctx` (`&egui::Context`) - The frame's egui context, before anything is laid out
pub fn popup_was_open(egui_ctx: &egui::Context) -> bool {
    egui_ctx.memory(|memory| {
        memory
            .areas()
            .visible_layer_ids()
            .iter()
            .any(|layer| layer.order == egui::Order::Foreground)
    })
}

/// Id of the examine panel's window (so the pointer check can ignore it)
const EXAMINE_ID: &str = "examine";

/// Returns true if the pointer is over an egui window or menu, so map clicks and hovers should
/// be ignored
///
/// The examine panel doesn't count: it appears because the pointer is over a monster, and if it
/// hid itself whenever the pointer reached it, it would flicker on and off. The menu bar doesn't
/// need checking either, because the map is always laid out below it.
///
/// * `egui_ctx` (`&egui::Context`) - The frame's egui context, after every window is laid out
pub fn pointer_over_ui(egui_ctx: &egui::Context) -> bool {
    let Some(pos) = egui_ctx.pointer_hover_pos() else {
        return false;
    };
    egui_ctx.layer_id_at(pos).is_some_and(|layer| {
        layer.order != egui::Order::Background && layer.id != egui::Id::new(EXAMINE_ID)
    })
}

/// Returns the examine panel's title: the name, marked "(unique)" for a unique, or
/// "(unique orc warlord)" for one labelled with a tier
///
/// * `description` (`&MonsterDescription`) - The monster
fn examine_title(description: &MonsterDescription) -> String {
    match (description.unique, &description.tier) {
        (true, Some(tier)) => format!("{} (unique {tier})", description.name),
        (true, None) => format!("{} (unique)", description.name),
        (false, _) => description.name.clone(),
    }
}

/// Lays out the examine panel for one monster in the top-right corner, below the menu bar
///
/// * `egui_ctx` (`&egui::Context`) - The frame's egui context
/// * `description` (`&MonsterDescription`) - What to show
pub fn examine_panel(egui_ctx: &egui::Context, description: &MonsterDescription) {
    egui::Window::new(examine_title(description))
        .id(egui::Id::new(EXAMINE_ID))
        .anchor(egui::Align2::RIGHT_TOP, [-8.0, 8.0])
        .collapsible(false)
        .resizable(false)
        .interactable(false)
        .default_width(320.0)
        .show(egui_ctx, |ui| {
            ui.label(&description.description);
            ui.separator();
            let mut condition = format!("It is {}", description.health);
            if let Some(build) = description.build {
                condition.push_str(&format!(", and looks {build}"));
            }
            condition.push('.');
            ui.label(condition);
            if let Some((current, max)) = description.hp {
                ui.label(format!("HP {current} / {max} (wizard)"));
            }
            ui.label(description.temperament);
            for note in &description.body_notes {
                ui.label(note);
            }
            let list = |ui: &mut egui::Ui, heading: &str, items: &[String]| {
                if !items.is_empty() {
                    ui.label(format!("{heading}: {}", items.join(", ")));
                }
            };
            list(ui, "Wielding", &description.wielding);
            list(ui, "Wearing", &description.wearing);
            list(ui, "Carrying", &description.carrying);
        });
}

/// What `settle_keyboard_focus` does with egui's keyboard focus
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Settle {
    /// No widget has focus: the game gets the keyboard
    Free,
    /// A text field has focus and keeps it: egui gets the keyboard
    Keep,
    /// Another widget has focus and loses it: the game gets the keyboard
    Surrender(egui::Id),
}

/// Decides what happens to egui's keyboard focus after the pass: only a text field keeps it
///
/// Typing into a text field needs the keyboard. Any other widget (a button, a menu item, a radio
/// button) only gets focus from Tab or a click, and keeping it would let Enter or Space press it
/// while the player is playing.
///
/// * `focused` (`Option<egui::Id>`) - The widget holding keyboard focus, if any
/// * `is_text_field` (`bool`) - Whether that widget is a text field
fn settle(focused: Option<egui::Id>, is_text_field: bool) -> Settle {
    match focused {
        None => Settle::Free,
        Some(_) if is_text_field => Settle::Keep,
        Some(id) => Settle::Surrender(id),
    }
}

/// Takes egui's keyboard focus away from anything but a text field, and returns whether egui
/// owns the keyboard (a text field has focus)
///
/// Call it after the pass has ended, so focus that egui moved at the end of the pass is settled
/// too. A widget counts as a text field if egui keeps text-editing state for it: every
/// `TextEdit`, and a `DragValue` once it has been clicked to type a number (it is drawn as a
/// `TextEdit` then).
///
/// * `egui_ctx` (`&egui::Context`) - The egui context, after the frame's pass
pub fn settle_keyboard_focus(egui_ctx: &egui::Context) -> bool {
    let focused = egui_ctx.memory(|memory| memory.focused());
    let is_text_field =
        focused.is_some_and(|id| egui::TextEdit::load_state(egui_ctx, id).is_some());
    match settle(focused, is_text_field) {
        Settle::Free => false,
        Settle::Keep => true,
        Settle::Surrender(id) => {
            egui_ctx.memory_mut(|memory| memory.surrender_focus(id));
            false
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use soulband_core::describe::describe_monster;
    use soulband_core::game_state::GameState;

    /// Window size the headless frames pretend to have, in egui points
    pub(crate) const SCREEN: egui::Vec2 = egui::vec2(1600.0, 900.0);

    /// Runs one egui frame without a window: `events` are the frame's input, `build` the UI code
    ///
    /// * `egui_ctx` (`&egui::Context`) - The context to run (created with `egui::Context::default`)
    /// * `events` (`Vec<egui::Event>`) - This frame's input events
    /// * `build` (`impl FnMut(&egui::Context)`) - Lays out the frame's UI
    pub(crate) fn run_frame(
        egui_ctx: &egui::Context,
        events: Vec<egui::Event>,
        build: impl FnMut(&egui::Context),
    ) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            events,
            ..Default::default()
        };
        // The output is what egui-macroquad would paint; there is nothing to paint it on.
        let _ = egui_ctx.run(input, build);
    }

    #[test]
    fn configure_allows_one_pass() {
        let egui_ctx = egui::Context::default();
        configure(&egui_ctx);
        let mut runs = 0;
        run_frame(&egui_ctx, Vec::new(), |egui_ctx| {
            runs += 1;
            egui_ctx.request_discard("test: ask for a second pass");
        });
        assert_eq!(runs, 1);
    }

    #[test]
    fn menu_height_is_whole_pixels() {
        let egui_ctx = egui::Context::default();
        for dpi_scale in [1.0, 1.25, 1.5, 2.0, 3.0] {
            let mut height = 0.0;
            run_frame(&egui_ctx, Vec::new(), |egui_ctx| {
                height = menu_bar(egui_ctx, false, Some(false), dpi_scale).height;
            });
            assert!(height >= 1.0, "dpi {dpi_scale}: height {height}");
            assert_eq!(height.fract(), 0.0, "dpi {dpi_scale}: height {height}");
        }
    }

    #[test]
    fn examine_panel_does_not_block_the_map() {
        let game = GameState::new_game(3);
        let monster = *game.monsters().first().expect("a new level has monsters");
        let description = describe_monster(&game.world, game.bestiary, monster, false).unwrap();
        let egui_ctx = egui::Context::default();
        // The examine panel sits in the top-right corner and this window at the top left.
        let windows = |egui_ctx: &egui::Context| {
            examine_panel(egui_ctx, &description);
            egui::Window::new("window")
                .fixed_pos([20.0, 40.0])
                .show(egui_ctx, |ui| ui.label("A window"));
        };
        let over_ui_at = |x: f32, y: f32| {
            let mut over = false;
            let moved = vec![egui::Event::PointerMoved(egui::pos2(x, y))];
            run_frame(&egui_ctx, moved, |egui_ctx| {
                windows(egui_ctx);
                over = pointer_over_ui(egui_ctx);
            });
            over
        };
        // egui measures a window on its first frame and shows it from the next.
        for _ in 0..2 {
            run_frame(&egui_ctx, Vec::new(), windows);
        }
        let on_panel = egui::pos2(SCREEN.x - 40.0, 20.0);
        let panel = egui::AreaState::load(&egui_ctx, egui::Id::new(EXAMINE_ID));
        assert!(panel.is_some_and(|panel| panel.rect().contains(on_panel)));
        assert!(over_ui_at(40.0, 50.0), "over the window");
        assert!(
            !over_ui_at(on_panel.x, on_panel.y),
            "over the examine panel"
        );
        assert!(!over_ui_at(SCREEN.x / 2.0, SCREEN.y / 2.0), "over the map");
    }

    #[test]
    fn examine_title_names_the_tier() {
        let mut game = GameState::new_game(3);
        game.clear_monsters();
        let mut title = |id: &str| {
            let species = game.bestiary.id(id).unwrap();
            let spot = game
                .level
                .positions()
                .find(|&p| game.wizard_place_monster(species, p).is_ok())
                .expect("a generated level has room");
            let monster = game.monster_at(spot).unwrap();
            examine_title(&describe_monster(&game.world, game.bestiary, monster, false).unwrap())
        };
        assert_eq!(title("azog"), "Azog the Defiler (unique orc warlord)");
        assert_eq!(title("grendel"), "Grendel (unique)");
        assert_eq!(title("orc_grunt"), "orc grunt");
    }

    #[test]
    fn only_text_fields_keep_keyboard_focus() {
        let id = egui::Id::new("widget");
        assert_eq!(settle(None, false), Settle::Free);
        assert_eq!(settle(Some(id), false), Settle::Surrender(id));
        assert_eq!(settle(Some(id), true), Settle::Keep);

        // The same with real widgets: focus a button, then a text field.
        let egui_ctx = egui::Context::default();
        let mut text = String::new();
        for focus_text_field in [false, true] {
            let mut focused = None;
            run_frame(&egui_ctx, Vec::new(), |egui_ctx| {
                egui::CentralPanel::default().show(egui_ctx, |ui| {
                    let button = ui.button("Populate level");
                    let field = ui.text_edit_singleline(&mut text);
                    let target = if focus_text_field { field } else { button };
                    target.request_focus();
                    focused = Some(target.id);
                });
            });
            assert_eq!(
                egui_ctx.memory(|m| m.focused()),
                focused,
                "egui gave it focus"
            );
            assert_eq!(settle_keyboard_focus(&egui_ctx), focus_text_field);
            let kept = egui_ctx.memory(|m| m.focused());
            assert_eq!(kept, focused.filter(|_| focus_text_field));
        }
    }
}
