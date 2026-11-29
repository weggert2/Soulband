//! The player's entity: what it is made of and how it is created.
//!
//! The player is not a distinct struct; like everything else on the map it is an entity in the
//! `hecs::World`, identified by its components (see `components`). This module just holds the
//! player's sprite and the one helper that spawns it with the right component set, so the rest of
//! the game refers to the player by querying for the `Player` marker rather than through a special
//! type. There is no behaviour to test here, so there are no rules.

use crate::components::{Footprint, Player, Position};
use crate::pos::Pos;
use crate::sprite::{Rgb, Sprite};

/// How the player looks: a white `@`
pub const PLAYER_SPRITE: Sprite = Sprite {
    glyph: '@',
    color: Rgb::WHITE,
    tile_id: 391,
};

/// Spawns the player at `pos` and returns its entity: a 1x1 white `@` with the `Player` marker
///
/// * `world` (`&mut hecs::World`) - The world to spawn into
/// * `pos` (`Pos`) - The player's starting position
pub fn spawn_player(world: &mut hecs::World, pos: Pos) -> hecs::Entity {
    world.spawn((Player, Position(pos), Footprint::ONE, PLAYER_SPRITE))
}
