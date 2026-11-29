//! The tileset image: where it is and how its tiles are laid out
//!
//! Shared by the game and the `tile_selector` tool (both binaries declare `mod tileset;`), so the
//! tile ids picked in the tool are the ones the game draws.
//!
//! Tiles are numbered row by row: tile id `n` is in column `n % TILES_PER_ROW`, row
//! `n / TILES_PER_ROW`.
//!
//! These describe the image file, so they only change if the image is replaced. The size a tile is
//! drawn at on screen is separate and changes with the window (see `Layout::fit`).
//!
//! # Rules
//!
//! - `layout_matches_image`  The image is exactly `TILES_PER_ROW` x `TILE_ROWS` tiles of
//!                           `TILE_SIZE_PX` pixels, so a replacement image with a different layout
//!                           fails a test instead of drawing the wrong tiles.

/// Path of the tileset image, relative to the directory the game is started from
pub const TILESET_PATH: &str = "assets/tiles.png";

/// Width and height in pixels of one tile in the tileset image
pub const TILE_SIZE_PX: f32 = 64.0;

/// Number of tiles in each row of the tileset image
pub const TILES_PER_ROW: u32 = 128;

/// Number of rows of tiles in the tileset image
// The game only needs `TILES_PER_ROW` to find a tile; `tile_selector` needs this to know where
// the tileset ends.
#[allow(
    dead_code,
    reason = "used by tile_selector and the tests, not the game"
)]
pub const TILE_ROWS: u32 = 32;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn layout_matches_image() {
        // Tests run from the crate directory, so step up to the workspace root like the game's
        // working directory.
        let path = format!("{}/../../{TILESET_PATH}", env!("CARGO_MANIFEST_DIR"));
        let mut header = [0u8; 24];
        std::fs::File::open(&path)
            .and_then(|mut file| file.read_exact(&mut header))
            .unwrap_or_else(|e| panic!("failed to read {path}: {e}"));

        // A PNG starts with an 8-byte signature, then the IHDR chunk: 4-byte length, "IHDR", then
        // width and height as big-endian u32s. Reading them directly avoids decoding the image.
        assert_eq!(&header[12..16], b"IHDR", "{path} is not a PNG");
        let width = u32::from_be_bytes(header[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(header[20..24].try_into().unwrap());

        let tile = TILE_SIZE_PX as u32;
        assert_eq!(width, TILES_PER_ROW * tile, "image width");
        assert_eq!(height, TILE_ROWS * tile, "image height");
    }
}
