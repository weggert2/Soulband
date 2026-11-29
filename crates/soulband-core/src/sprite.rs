//! How things look: colours, glyphs and tile ids
//!
//! # Rules
//!
//! - `parse_hex_colours`  A colour in a data file is written `#rrggbb` (six hex digits); anything
//!                        else is an error.

use serde::Deserialize;

/// An RGB colour. Frontend-independent; the renderer converts it to its own colour type.
///
/// Data files write colours as `"#rrggbb"`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const WHITE: Rgb = Rgb::new(255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Rgb { r, g, b }
    }
}

impl TryFrom<String> for Rgb {
    type Error = String;

    /// Parses `#rrggbb`
    ///
    /// * `text` (`String`) - The colour as written in a data file
    fn try_from(text: String) -> Result<Self, Self::Error> {
        let bad = || format!("bad colour \"{text}\": expected \"#rrggbb\"");
        let hex = text.strip_prefix('#').ok_or_else(bad)?;
        if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(bad());
        }
        let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| bad());
        Ok(Rgb::new(channel(0)?, channel(2)?, channel(4)?))
    }
}

/// How an entity looks: its ASCII glyph and colour, and its tile in the tileset.
///
/// Also a component: every entity drawn on the map has one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sprite {
    pub glyph: char,
    pub color: Rgb,
    pub tile_id: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `#rrggbb` parses in either case; missing hash, wrong length or non-hex digits are errors
    #[test]
    fn parse_hex_colours() {
        assert_eq!(
            Rgb::try_from("#8a9A5b".to_string()),
            Ok(Rgb::new(0x8a, 0x9a, 0x5b))
        );
        for bad in ["8a9a5b", "#8a9a5", "#8a9a5bb", "#8a9a5g", "", "#"] {
            assert!(Rgb::try_from(bad.to_string()).is_err(), "{bad:?}");
        }
    }
}
