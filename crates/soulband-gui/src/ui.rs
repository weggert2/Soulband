//! egui layout: the loading screen, the menu bar and the examine panel
//!
//! Everything egui draws in a frame is laid out inside one `egui_macroquad::ui` pass (see
//! `App::frame`); egui-macroquad paints only the last pass of a frame, so a second call would
//! erase the first.

use egui_macroquad::egui;
use macroquad::text::Font;
use macroquad::{color, text, window};
use soulband_core::describe::MonsterDescription;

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

/// Lays out this frame's top menu bar (File, Options, and Wizard in wizard mode) and returns its
/// height
///
/// Call it inside the frame's single `egui_macroquad::ui` pass, before anything that needs the
/// map layout: the returned height is this frame's, so the map can be fitted below it. The pass
/// is painted later by `egui_macroquad::draw()`, on top of the map.
///
/// The height is returned in macroquad screen units (the units of `screen_width()` and the
/// default camera): egui points * `pixels_per_point` gives physical pixels, and dividing by the
/// window's DPI scale gives screen units. With the default `high_dpi: false` the DPI scale is 1.
///
/// The File menu's Save and Load are placeholders until there is a save system; Quit exits.
///
/// * `egui_ctx` (`&egui::Context`) - The frame's egui context
/// * `use_graphics` (`&mut bool`) - Current state of the use_graphics setting; toggled when the
///   menu item is clicked
/// * `wizard_window` (`Option<&mut bool>`) - Whether the wizard window is open; `None` outside
///   wizard mode, which hides the Wizard menu
pub fn menu_bar(
    egui_ctx: &egui::Context,
    use_graphics: &mut bool,
    wizard_window: Option<&mut bool>,
) -> f32 {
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
                    std::process::exit(0);
                }
            });
            ui.menu_button("Options", |ui| {
                let check_mark = if *use_graphics { "✓ " } else { "  " };
                let label = format!("{}Use Graphics", check_mark);
                if ui.button(label).clicked() {
                    *use_graphics = !*use_graphics;
                }
            });
            if let Some(open) = wizard_window {
                ui.menu_button("Wizard", |ui| {
                    let check_mark = if *open { "✓ " } else { "  " };
                    if ui.button(format!("{check_mark}Wizard window")).clicked() {
                        *open = !*open;
                        ui.close_menu();
                    }
                });
            }
        });
    });

    // The panel's rect spans the whole bar (including its frame), in egui points.
    panel_response.response.rect.height() * egui_ctx.pixels_per_point()
        / macroquad::miniquad::window::dpi_scale()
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

/// Lays out the examine panel for one monster in the top-right corner, below the menu bar
///
/// * `egui_ctx` (`&egui::Context`) - The frame's egui context
/// * `description` (`&MonsterDescription`) - What to show
pub fn examine_panel(egui_ctx: &egui::Context, description: &MonsterDescription) {
    let title = if description.unique {
        format!("{} (unique)", description.name)
    } else {
        description.name.clone()
    };
    egui::Window::new(title)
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

/// Switches egui to the JetBrains Mono font; only does the work on the first call
///
/// * `egui_ctx` (`&egui::Context`) - The egui context to configure
pub fn load_fonts_once(egui_ctx: &egui::Context) {
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::Ordering::Relaxed;

    static FONTS_LOADED: AtomicBool = AtomicBool::new(false);
    if FONTS_LOADED.load(Relaxed) {
        // Already loaded, nothing to do.
        return;
    }

    let mut fonts = egui::FontDefinitions::default();

    // Load JetBrainsMono font data
    fonts.font_data.insert(
        "jetbrains".to_owned(),
        egui::FontData::from_static(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/ttf/JetBrainsMono-Regular.ttf"
        )))
        .into(),
    );

    // Set JetBrainsMono as the first priority font
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "jetbrains".to_owned());

    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, "jetbrains".to_owned());

    egui_ctx.set_fonts(fonts);
    FONTS_LOADED.store(true, Relaxed);
}
