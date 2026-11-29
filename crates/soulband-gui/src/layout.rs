//! Fits the whole map into the window below the menu bar.
//!
//! # Rules
//!
//! - `whole_map_fits_window`                          The map is drawn at the largest whole-pixel
//!                                                    tile size at which all of it fits below the
//!                                                    menu bar, and it stays inside the window
//!                                                    (property test, over random window and menu
//!                                                    bar sizes).
//! - `test_fit_default_window`                        The default window fits the default-size map
//!                                                    at 20 px tiles, centred vertically below the
//!                                                    menu bar (pins how the game looks at
//!                                                    startup).
//! - `test_fit_tiny_window_clamps_and_pins_top_left`  A window too small for 1 px tiles still gets
//!                                                    1 px tiles, with the map pinned to the
//!                                                    top-left below the menu bar.
//! - `test_fit_zero_cols_panics`                      A map with no columns panics, because an
//!                                                    empty map can only come from a bug upstream.
//! - `test_fit_zero_rows_panics`                      A map with no rows panics too.
//! - `test_fit_negative_size_panics`                  So does a map with a negative size.
//! - `screen_to_tile_inverts_tile_to_screen`          `screen_to_tile` undoes `tile_to_screen`:
//!                                                    every point inside a tile's square maps back
//!                                                    to that tile (property test).
//! - `off_map_is_none`                                Points outside the map (left of, above, right
//!                                                    of or below it) map to no tile.
//! - `sprite_square_fills_shorter_side`               An entity's glyph or tile is one square as
//!                                                    big as its footprint's shorter side, centred
//!                                                    in the footprint: a 2x2 monster draws twice
//!                                                    the normal size, a 3x1 one normal size over
//!                                                    its middle tile.

use soulband_core::components::Footprint;
use soulband_core::pos::Pos;

/// Where and how big the map is drawn this frame
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Layout {
    /// Side length of one tile in screen pixels (a whole number, at least 1)
    pub tile_size: f32,
    /// Screen x of the map's top-left corner
    pub origin_x: f32,
    /// Screen y of the map's top-left corner (at or below the menu bar)
    pub origin_y: f32,
    /// Map width in tiles
    pub cols: i32,
    /// Map height in tiles
    pub rows: i32,
}

impl Layout {
    /// Computes the largest whole-pixel tile size at which `cols x rows` tiles fit below the menu
    /// bar, and centers the map in the remaining area
    ///
    /// The tile size is clamped to at least 1 px, so in an absurdly small window the map can clip.
    /// In that case the slack is negative and the map is pinned to the top-left of the area below
    /// the menu bar rather than centred, so it never draws over the menu. Origins are floored to
    /// whole pixels relative to the area so tile edges stay crisp.
    ///
    /// * `screen_w` (`f32`) - Window width in pixels
    /// * `screen_h` (`f32`) - Window height in pixels
    /// * `menu_h` (`f32`) - Menu bar height in pixels
    /// * `cols` (`i32`) - Map width in tiles
    /// * `rows` (`i32`) - Map height in tiles
    ///
    /// # Panics
    ///
    /// Panics if `cols` or `rows` isn't positive. Every level has at least one tile, so an empty
    /// map here is a bug upstream.
    pub fn fit(screen_w: f32, screen_h: f32, menu_h: f32, cols: i32, rows: i32) -> Layout {
        assert!(
            cols > 0 && rows > 0,
            "Layout::fit: map must be at least 1x1, got {cols}x{rows}"
        );
        let area_h = screen_h - menu_h;
        let tile_size = (screen_w / cols as f32)
            .min(area_h / rows as f32)
            .floor()
            .max(1.0);

        let slack_x = (screen_w - cols as f32 * tile_size).max(0.0);
        let slack_y = (area_h - rows as f32 * tile_size).max(0.0);

        Layout {
            tile_size,
            origin_x: (slack_x / 2.0).floor(),
            origin_y: menu_h + (slack_y / 2.0).floor(),
            cols,
            rows,
        }
    }

    /// Returns where to draw an entity's sprite: (left, top, side) in screen pixels
    ///
    /// * `pos` (`Pos`) - The footprint's top-left tile
    /// * `footprint` (`Footprint`) - The tiles the entity covers
    pub fn sprite_square(&self, pos: Pos, footprint: Footprint) -> (f32, f32, f32) {
        let (left, top) = self.tile_to_screen(pos);
        let width = footprint.width as f32 * self.tile_size;
        let height = footprint.height as f32 * self.tile_size;
        let side = footprint.shorter_side() as f32 * self.tile_size;
        (
            left + 0.5 * (width - side),
            top + 0.5 * (height - side),
            side,
        )
    }

    /// Converts a screen position (such as the mouse) to the tile under it, or `None` if it isn't
    /// over the map
    ///
    /// * `x` (`f32`) - Screen x in pixels
    /// * `y` (`f32`) - Screen y in pixels
    pub fn screen_to_tile(&self, x: f32, y: f32) -> Option<Pos> {
        // floor, not `as i32`: casting truncates towards zero, which would put points just left
        // of or above the map in column or row 0.
        let col = ((x - self.origin_x) / self.tile_size).floor();
        let row = ((y - self.origin_y) / self.tile_size).floor();
        let on_map = col >= 0.0 && row >= 0.0 && col < self.cols as f32 && row < self.rows as f32;
        on_map.then(|| Pos::new(col as i32, row as i32))
    }

    /// Converts a tile position to the screen position of the tile's top-left corner
    ///
    /// * `pos` (`Pos`) - Tile position
    pub fn tile_to_screen(&self, pos: Pos) -> (f32, f32) {
        (
            self.origin_x + pos.x as f32 * self.tile_size,
            self.origin_y + pos.y as f32 * self.tile_size,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::{prop_assert, proptest, ProptestConfig};
    use soulband_core::level::Level;

    /// The default window with a 24 px menu bar fits the default-size map at 20 px tiles
    #[test]
    fn test_fit_default_window() {
        let layout = Layout::fit(
            crate::DEFAULT_WINDOW_WIDTH as f32,
            crate::DEFAULT_WINDOW_HEIGHT as f32,
            24.0,
            Level::DEFAULT_WIDTH,
            Level::DEFAULT_HEIGHT,
        );
        // These pin how the game looks at startup on purpose: if the window or level size
        // changes, this should fail and the numbers be redone. The width allows
        // DEFAULT_WINDOW_WIDTH / DEFAULT_WIDTH px per tile and the height
        // (DEFAULT_WINDOW_HEIGHT - 24) / DEFAULT_HEIGHT; the smaller one wins, and the leftover
        // height is split above and below.
        assert_eq!(layout.tile_size, 20.0);
        assert_eq!(layout.origin_x, 0.0);
        assert_eq!(layout.origin_y, 24.0 + 138.0);
    }

    /// A window too small for 1 px tiles clamps to 1 px and pins the map below the menu bar
    #[test]
    fn test_fit_tiny_window_clamps_and_pins_top_left() {
        let layout = Layout::fit(
            50.0,
            40.0,
            24.0,
            Level::DEFAULT_WIDTH,
            Level::DEFAULT_HEIGHT,
        );
        assert_eq!(layout.tile_size, 1.0);
        assert_eq!(layout.origin_x, 0.0);
        assert_eq!(layout.origin_y, 24.0);
    }

    #[test]
    #[should_panic(expected = "map must be at least 1x1, got 0x1")]
    fn test_fit_zero_cols_panics() {
        Layout::fit(
            crate::DEFAULT_WINDOW_WIDTH as f32,
            crate::DEFAULT_WINDOW_HEIGHT as f32,
            24.0,
            0,
            1,
        );
    }

    #[test]
    #[should_panic(expected = "map must be at least 1x1, got 1x0")]
    fn test_fit_zero_rows_panics() {
        Layout::fit(
            crate::DEFAULT_WINDOW_WIDTH as f32,
            crate::DEFAULT_WINDOW_HEIGHT as f32,
            24.0,
            1,
            0,
        );
    }

    #[test]
    #[should_panic(expected = "map must be at least 1x1, got -1x1")]
    fn test_fit_negative_size_panics() {
        Layout::fit(
            crate::DEFAULT_WINDOW_WIDTH as f32,
            crate::DEFAULT_WINDOW_HEIGHT as f32,
            24.0,
            -1,
            1,
        );
    }

    /// 1x1 fills its tile, 2x2 is one square over all four, 3x1 is one tile-size square in the
    /// middle tile, and 1x2 sits in the middle of its two rows
    #[test]
    fn sprite_square_fills_shorter_side() {
        let layout = Layout {
            tile_size: 10.0,
            origin_x: 100.0,
            origin_y: 50.0,
            cols: 20,
            rows: 20,
        };
        let at = Pos::new(2, 3);
        assert_eq!(
            layout.sprite_square(at, Footprint::ONE),
            (120.0, 80.0, 10.0)
        );
        assert_eq!(
            layout.sprite_square(at, Footprint::new(2, 2)),
            (120.0, 80.0, 20.0)
        );
        assert_eq!(
            layout.sprite_square(at, Footprint::new(3, 1)),
            (130.0, 80.0, 10.0)
        );
        assert_eq!(
            layout.sprite_square(at, Footprint::new(1, 2)),
            (120.0, 85.0, 10.0)
        );
    }

    /// Points just outside each edge of the map, and far away, are not over any tile
    #[test]
    fn off_map_is_none() {
        let layout = Layout::fit(800.0, 600.0, 24.0, 10, 5);
        let left = layout.origin_x;
        let top = layout.origin_y;
        let right = left + 10.0 * layout.tile_size;
        let bottom = top + 5.0 * layout.tile_size;
        assert_eq!(layout.screen_to_tile(left, top), Some(Pos::new(0, 0)));
        assert_eq!(
            layout.screen_to_tile(right - 0.5, bottom - 0.5),
            Some(Pos::new(9, 4))
        );
        for (x, y) in [
            (left - 0.5, top),
            (left, top - 0.5),
            (right, top),
            (left, bottom),
            (-1000.0, -1000.0),
            (5000.0, 5000.0),
        ] {
            assert_eq!(layout.screen_to_tile(x, y), None, "({x}, {y})");
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// Any point inside a tile's square on screen maps back to that tile
        #[test]
        fn screen_to_tile_inverts_tile_to_screen(
            screen_w in 200.0f32..=4000.0,
            screen_h in 200.0f32..=4000.0,
            menu_h in 0.0f32..=60.0,
            col in 0i32..Level::DEFAULT_WIDTH,
            row in 0i32..Level::DEFAULT_HEIGHT,
            fx in 0.0f32..0.99,
            fy in 0.0f32..0.99,
        ) {
            let layout = Layout::fit(screen_w, screen_h, menu_h, Level::DEFAULT_WIDTH, Level::DEFAULT_HEIGHT);
            let (x, y) = layout.tile_to_screen(Pos::new(col, row));
            let point = (x + fx * layout.tile_size, y + fy * layout.tile_size);
            prop_assert!(
                layout.screen_to_tile(point.0, point.1) == Some(Pos::new(col, row)),
                "point {:?} in tile ({}, {}) maps to {:?}\nlayout: {:?}",
                point, col, row, layout.screen_to_tile(point.0, point.1), layout
            );
        }

        /// The default-size map fits below the menu bar at the largest whole-pixel tile size
        #[test]
        fn whole_map_fits_window(
            screen_w in 200.0f32..=4000.0,
            screen_h in 200.0f32..=4000.0,
            menu_h in 0.0f32..=60.0,
        ) {
            let (cols, rows) = (Level::DEFAULT_WIDTH, Level::DEFAULT_HEIGHT);
            let layout = Layout::fit(screen_w, screen_h, menu_h, cols, rows);
            let area_h = screen_h - menu_h;
            let map_w = cols as f32 * layout.tile_size;
            let map_h = rows as f32 * layout.tile_size;
            let describe = format!(
                "screen: {screen_w}x{screen_h}, menu_h: {menu_h}, map: {cols}x{rows}\nlayout: {layout:?}"
            );

            prop_assert!(map_w <= screen_w, "map wider than window\n{}", describe);
            prop_assert!(map_h <= area_h, "map taller than area below menu\n{}", describe);
            prop_assert!(layout.origin_y >= menu_h, "map starts above menu bottom\n{}", describe);
            prop_assert!(layout.origin_x >= 0.0, "map starts left of window\n{}", describe);
            prop_assert!(
                layout.origin_x + map_w <= screen_w && layout.origin_y + map_h <= screen_h,
                "map extends past window\n{}",
                describe
            );

            if screen_w >= cols as f32 && area_h >= rows as f32 {
                let bigger = layout.tile_size + 1.0;
                prop_assert!(
                    cols as f32 * bigger > screen_w || rows as f32 * bigger > area_h,
                    "tile_size + 1 would still fit\n{}",
                    describe
                );
            }
        }
    }
}
