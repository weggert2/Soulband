//! Drawing the map and the entities on it
//!
//! What gets drawn where is worked out by pure functions (`draw_order` here,
//! `Layout::sprite_square` in `layout.rs`) so tests can check it without a window; the
//! `Renderer` methods only hand the results to macroquad.
//!
//! The tileset image is read the first time graphics are used, not at startup: ASCII glyphs are
//! the default, and a run that never turns graphics on never needs the image.
//!
//! # Rules
//!
//! - `test_tile_sprite_glyphs`  Wall, floor and door tiles draw as `#`, `.` and `+`.
//! - `player_drawn_last`        Every entity with a position, footprint and sprite is drawn once;
//!                              monsters come first, in row-major order, and the player last, so
//!                              the player is always on top and the order is the same every frame
//!                              whatever order the world stores entities in.

use macroquad::shapes;
use macroquad::text::Font;
use macroquad::texture::Texture2D;

use soulband_core::components::{Footprint, Player, Position};
use soulband_core::level::{Level, TileType};
use soulband_core::pos::Pos;
use soulband_core::sprite::{Rgb, Sprite};

use crate::layout::Layout;
use crate::tileset::{TILESET_PATH, TILES_PER_ROW, TILE_SIZE_PX};

/// Converts a frontend-independent colour into a macroquad colour.
///
/// * `rgb` (`Rgb`) - The colour to convert
fn to_color(rgb: Rgb) -> macroquad::color::Color {
    macroquad::color::Color::from_rgba(rgb.r, rgb.g, rgb.b, 255)
}

// PLACEHOLDER tileset ids: these have not been chosen yet. Pick real ones by browsing the tileset
// with `cargo run --bin tile_selector`, then replace these values.
/// Tileset id for wall tiles (PLACEHOLDER, pick with `cargo run --bin tile_selector`)
const WALL_TILE_ID: u32 = 0;
/// Tileset id for floor tiles (PLACEHOLDER, pick with `cargo run --bin tile_selector`)
const FLOOR_TILE_ID: u32 = 0;
/// Tileset id for door tiles (PLACEHOLDER, pick with `cargo run --bin tile_selector`)
const DOOR_TILE_ID: u32 = 0;

/// Returns how a tile type looks: Wall `#` grey, Floor `.` dark grey, Door `+` brown
///
/// * `tile_type` (`TileType`) - The kind of terrain to look up
fn tile_sprite(tile_type: TileType) -> Sprite {
    match tile_type {
        TileType::Wall => Sprite {
            glyph: '#',
            color: Rgb::new(128, 128, 128),
            tile_id: WALL_TILE_ID,
        },
        TileType::Floor => Sprite {
            glyph: '.',
            color: Rgb::new(80, 80, 80),
            tile_id: FLOOR_TILE_ID,
        },
        TileType::Door => Sprite {
            glyph: '+',
            color: Rgb::new(150, 100, 50),
            tile_id: DOOR_TILE_ID,
        },
    }
}

/// Returns what to draw for every entity on the map, in drawing order: everything except the
/// player sorted by row then column, then the player
///
/// * `world` (`&hecs::World`) - The entities
pub fn draw_order(world: &hecs::World) -> Vec<(Pos, Footprint, Sprite)> {
    let mut drawables: Vec<(bool, Pos, Footprint, Sprite)> = world
        .query::<(&Position, &Footprint, &Sprite, Option<&Player>)>()
        .iter()
        .map(|(pos, footprint, sprite, player)| (player.is_some(), pos.0, *footprint, *sprite))
        .collect();
    drawables.sort_by_key(|&(is_player, pos, _, _)| (is_player, pos.y, pos.x));
    drawables
        .into_iter()
        .map(|(_, pos, footprint, sprite)| (pos, footprint, sprite))
        .collect()
}

/// What sprites are drawn with this frame
#[derive(Clone, Copy)]
enum Look<'a> {
    /// ASCII glyphs in this font
    Glyphs(&'a Font),
    /// Tiles from this tileset image
    Tiles(&'a Texture2D),
}

/// Handles rendering of entities, tiles, and debug overlays
pub struct Renderer {
    /// Font used for ASCII glyph rendering
    font: Font,
    /// Texture containing the tile graphics (laid out as described in `tileset.rs`); `None` until
    /// graphics are first turned on
    tileset: Option<Texture2D>,
}

impl Renderer {
    /// Creates a renderer with no tileset loaded yet (it's read the first time graphics are used)
    ///
    /// * `font` (`Font`) - Font to use for ASCII glyphs
    pub fn new(font: Font) -> Self {
        Renderer {
            font,
            tileset: None,
        }
    }

    /// Returns what to draw sprites with this frame, reading the tileset the first time graphics
    /// are used
    ///
    /// * `use_graphics` (`bool`) - If true, use the tileset; if false, use ASCII glyphs
    fn look(&mut self, use_graphics: bool) -> Look<'_> {
        if use_graphics {
            Look::Tiles(self.tileset.get_or_insert_with(load_tileset))
        } else {
            Look::Glyphs(&self.font)
        }
    }

    /// Draws every entity that has a position, a footprint and a sprite, in `draw_order`
    ///
    /// * `world` (`&hecs::World`) - The entities to draw
    /// * `layout` (`&Layout`) - This frame's tile size and map origin
    /// * `use_graphics` (`bool`) - If true, use tileset; if false, use ASCII glyphs
    pub fn draw_entities(&mut self, world: &hecs::World, layout: &Layout, use_graphics: bool) {
        let look = self.look(use_graphics);
        for (pos, footprint, sprite) in draw_order(world) {
            let (x, y, size_px) = layout.sprite_square(pos, footprint);
            draw_sprite(look, &sprite, x, y, size_px);
        }
    }

    /// Draws every tile of the level, one tile per grid cell, at this frame's tile size and offset
    ///
    /// * `level` (`&Level`) - The level to draw
    /// * `layout` (`&Layout`) - This frame's tile size and map origin
    /// * `use_graphics` (`bool`) - If true, use tileset; if false, use ASCII glyphs
    pub fn draw_level(&mut self, level: &Level, layout: &Layout, use_graphics: bool) {
        let look = self.look(use_graphics);
        for y in 0..level.height {
            for x in 0..level.width {
                let pos: Pos = Pos::new(x, y);
                let tile_idx: usize = level.idx(pos).expect("loop stays within level bounds");
                let sprite: Sprite = tile_sprite(level.tiles[tile_idx].tile_type);
                let (screen_x, screen_y): (f32, f32) = layout.tile_to_screen(pos);
                draw_sprite(look, &sprite, screen_x, screen_y, layout.tile_size);
            }
        }
    }

    /// Draws a debug grid overlay showing tile boundaries, over the map rectangle only
    ///
    /// * `layout` (`&Layout`) - This frame's tile size and map origin
    /// * `cols` (`i32`) - Map width in tiles
    /// * `rows` (`i32`) - Map height in tiles
    pub fn draw_grid(&self, layout: &Layout, cols: i32, rows: i32) {
        let left: f32 = layout.origin_x;
        let top: f32 = layout.origin_y;
        let right: f32 = left + cols as f32 * layout.tile_size;
        let bottom: f32 = top + rows as f32 * layout.tile_size;

        // draw vertical lines, one per tile edge including both outer edges
        for col in 0..=cols {
            let x: f32 = left + col as f32 * layout.tile_size;
            shapes::draw_line(x, top, x, bottom, 1.0, macroquad::color::GRAY);
        }

        // draw horizontal lines, one per tile edge including both outer edges
        for row in 0..=rows {
            let y: f32 = top + row as f32 * layout.tile_size;
            shapes::draw_line(left, y, right, y, 1.0, macroquad::color::GRAY);
        }
    }
}

/// Draws one sprite in a square on screen, as a glyph or a tile depending on `look`
///
/// * `look` (`Look`) - What sprites are drawn with this frame
/// * `sprite` (`&Sprite`) - The sprite to draw
/// * `screen_x` (`f32`) - X position of the square's left edge in pixels
/// * `screen_y` (`f32`) - Y position of the square's top edge in pixels
/// * `size_px` (`f32`) - Side length of the square in pixels
fn draw_sprite(look: Look, sprite: &Sprite, screen_x: f32, screen_y: f32, size_px: f32) {
    match look {
        Look::Glyphs(font) => draw_glyph(font, sprite, screen_x, screen_y, size_px),
        Look::Tiles(tileset) => draw_tile(tileset, sprite, screen_x, screen_y, size_px),
    }
}

/// Draws a sprite's ASCII glyph centered within a square on screen
///
/// * `font` (`&Font`) - The font to draw the glyph in
/// * `sprite` (`&Sprite`) - The sprite to draw (glyph and colour)
/// * `screen_x` (`f32`) - X position of the square's left edge in pixels
/// * `screen_y` (`f32`) - Y position of the square's top edge in pixels
/// * `size_px` (`f32`) - Side length of the square in pixels (also the font size)
fn draw_glyph(font: &Font, sprite: &Sprite, screen_x: f32, screen_y: f32, size_px: f32) {
    let font_size: f32 = size_px;
    let glyph_str: String = sprite.glyph.to_string();

    let text_dimensions: macroquad::text::TextDimensions =
        macroquad::text::measure_text(&glyph_str, Some(font), font_size as u16, 1.0);

    // Center horizontally and vertically
    let x_offset: f32 = 0.5 * (size_px - text_dimensions.width);
    let y_offset: f32 = 0.5 * (size_px - text_dimensions.height) + text_dimensions.offset_y;

    macroquad::text::draw_text_ex(
        &glyph_str,
        screen_x + x_offset,
        screen_y + y_offset,
        macroquad::text::TextParams {
            font: Some(font),
            font_size: font_size as u16,
            color: to_color(sprite.color),
            ..Default::default()
        },
    );
}

/// Draws a sprite's tile from the tileset, scaled to a square on screen
///
/// * `tileset` (`&Texture2D`) - The tileset image
/// * `sprite` (`&Sprite`) - The sprite to draw (for its tile_id)
/// * `screen_x` (`f32`) - X position of the square's left edge in pixels
/// * `screen_y` (`f32`) - Y position of the square's top edge in pixels
/// * `size_px` (`f32`) - Side length of the square in pixels
fn draw_tile(tileset: &Texture2D, sprite: &Sprite, screen_x: f32, screen_y: f32, size_px: f32) {
    let tile_x: f32 = (sprite.tile_id % TILES_PER_ROW) as f32; // column in tileset
    let tile_y: f32 = (sprite.tile_id / TILES_PER_ROW) as f32; // row in tileset

    // Source rectangle in the tileset image
    let src_rect = macroquad::math::Rect {
        x: tile_x * TILE_SIZE_PX,
        y: tile_y * TILE_SIZE_PX,
        w: TILE_SIZE_PX,
        h: TILE_SIZE_PX,
    };

    macroquad::texture::draw_texture_ex(
        tileset,
        screen_x,
        screen_y,
        macroquad::color::WHITE, // WHITE = no tint, draw with original colors
        macroquad::texture::DrawTextureParams {
            source: Some(src_rect),
            dest_size: Some(macroquad::math::Vec2::new(size_px, size_px)),
            ..Default::default()
        },
    );
}

/// Reads and decodes the tileset image at `TILESET_PATH`
///
/// # Panics
///
/// Panics if the image can't be read or decoded. It ships with the game, so that means a broken
/// install, and graphics can't be drawn without it.
fn load_tileset() -> Texture2D {
    let bytes: Vec<u8> = std::fs::read(TILESET_PATH)
        .unwrap_or_else(|e| panic!("failed to read tileset {TILESET_PATH}: {e}"));
    Texture2D::from_file_with_format(&bytes, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wall, Floor, and Door tiles draw as `#`, `.`, and `+` in ASCII mode
    #[test]
    fn test_tile_sprite_glyphs() {
        assert_eq!(tile_sprite(TileType::Wall).glyph, '#');
        assert_eq!(tile_sprite(TileType::Floor).glyph, '.');
        assert_eq!(tile_sprite(TileType::Door).glyph, '+');
    }

    /// A new game's entities are all drawn once, monsters in row order, the player last
    #[test]
    fn player_drawn_last() {
        let game = soulband_core::game_state::GameState::new_game(21);
        let order = draw_order(&game.world);
        assert_eq!(order.len(), game.monsters().len() + 1);
        let (last_pos, _, last_sprite) = *order.last().unwrap();
        assert_eq!(last_pos, game.player_pos());
        assert_eq!(last_sprite, soulband_core::player::PLAYER_SPRITE);
        let monsters = &order[..order.len() - 1];
        assert!(monsters
            .windows(2)
            .all(|pair| (pair[0].0.y, pair[0].0.x) <= (pair[1].0.y, pair[1].0.x)));
        // Same order every time.
        assert_eq!(draw_order(&game.world), order);
    }
}
