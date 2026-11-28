use egui_macroquad::egui;
use macroquad::text::Font;
use macroquad::{color, text, window};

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

/// Builds this frame's top menu bar with File and Options menus and returns its height
///
/// Lays out a menu bar at the top of the window using egui. Currently includes:
/// - File menu with Save (TODO), Load (TODO), and Quit options
/// - Options menu with Use Graphics option (TODO)
///
/// The Quit option will immediately exit the application. Save and Load options
/// are placeholders pending implementation of serialization system.
///
/// This only runs egui's layout pass; it doesn't paint. Call it before drawing the map, so the
/// returned height is this frame's, and call `egui_macroquad::draw()` at the end of the frame so
/// the menu is painted on top.
///
/// The height is returned in macroquad screen units (the units of `screen_width()` and the
/// default camera): egui points * `pixels_per_point` gives physical pixels, and dividing by the
/// window's DPI scale gives screen units. With the default `high_dpi: false` the DPI scale is 1.
///
/// * `use_graphics` (`&mut bool`) - Current state of the use_graphics setting; toggled when the
///   menu item is clicked
/// * `use_fonts` (`bool`) - If true, switch egui to the JetBrains Mono font (configured once)
pub fn build_menu_bar(use_graphics: &mut bool, use_fonts: bool) -> f32 {
    let mut menu_h: f32 = 0.0;

    egui_macroquad::ui(|egui_ctx| {
        // Configure egui fonts on first call if use_fonts is true
        if use_fonts {
            load_fonts_once(egui_ctx);
        }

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
            });
        });

        // The panel's rect spans the whole bar (including its frame), in egui points.
        menu_h = panel_response.response.rect.height() * egui_ctx.pixels_per_point()
            / macroquad::miniquad::window::dpi_scale();
    });

    menu_h
}

/// Switches egui to the JetBrains Mono font; only does the work on the first call
///
/// * `egui_ctx` (`&egui::Context`) - The egui context to configure
fn load_fonts_once(egui_ctx: &egui::Context) {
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
