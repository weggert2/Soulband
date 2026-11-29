//! Brogue-style accretion level generator.
//!
//! The pipeline is: fill with walls, carve a first room, attach rooms by accretion, add loops,
//! then turn doorways into doors. `Level::generate` is the public entry point and delegates here.
//!
//! # Rules
//!
//! Shape:
//! - `grid_shape_and_solid_border`         The grid has `width * height` tiles, and every tile on
//!                                         the map border is a wall.
//!
//! Rooms:
//! - `room_sizes_and_margins`              Every room is small/medium (`ROOM_WIDTH` by
//!                                         `ROOM_HEIGHT`) or a large hall (`LARGE_HALL_WIDTH` by
//!                                         `LARGE_HALL_HEIGHT`), with at least one wall between it
//!                                         and the map border.
//! - `first_room_is_centred_large_hall`    The first room is a large hall whose centre is within
//!                                         `FIRST_ROOM_MAX_CENTER_OFFSET` tiles of the level centre
//!                                         on each axis.
//! - `rooms_are_separated`                 No two rooms overlap or touch, even diagonally.
//! - `room_bookkeeping`                    There are at most `MAX_ROOMS + 1` rooms (the first plus
//!                                         attached ones), `rooms[i].id == i`, and a tile has room
//!                                         id `i` exactly when it lies inside room `i`'s bounding
//!                                         box.
//!
//! Candidates (rooms designed on a scratch grid before they are placed):
//! - `door_sites_are_valid`                At most one door site per direction. Each is a closed
//!                                         cell with exactly one open neighbour, behind it, and the
//!                                         `DOOR_SITE_RAY_LENGTH` cells in front of it are closed.
//! - `hallway_geometry`                    A hallway is straight and one tile wide, starts next to
//!                                         the room, has a length in `HORIZONTAL_HALLWAY_LENGTH` or
//!                                         `VERTICAL_HALLWAY_LENGTH`, and leaves a single door site
//!                                         just past its far end.
//! - `fit_check_matches_the_rule`          A candidate fits only if every open cell, and the 8
//!                                         cells around it, are on the map and closed, so a placed
//!                                         room never touches existing open space.
//!
//! Connectivity, loops, and doors:
//! - `open_tiles_are_connected`            Every open tile (floor or door) can reach every other
//!                                         one in up/down/left/right steps.
//! - `loop_rule_holds_on_final_level`      No inner wall has open tiles on two opposite sides that
//!                                         are more than `LOOP_MIN_DISTANCE` steps apart by
//!                                         walking.
//! - `every_open_tile_is_accounted_for`    Every open tile is exactly one of: room, hallway, or
//!                                         doorway. Hallway and doorway tiles have no room id, and
//!                                         every door is a doorway.
//!
//! Determinism:
//! - `regeneration_replaces_everything`    Generating from seed `b` over a level already generated
//!                                         from seed `a` gives exactly the same level as a fresh
//!                                         one from `b`.
//! - `seed_42_level_is_pinned`             Seed 42's level is pinned, so a change to how generation
//!                                         uses the RNG shows up.
//!
//! Tendencies (checked over seeds `0..100` together, not per level):
//! - `door_ratio_over_100_seeds`           About `DOOR_CHANCE_PERCENT` (60%) of doorways become
//!                                         doors.
//! - `some_large_hall_besides_first_room`  Large halls appear after the first room, not only as the
//!                                         first room.
//! - `small_medium_rooms_are_majority`     Small and medium rooms are the majority.

use std::ops::RangeInclusive;

use crate::rng::GameRng;
use rand::RngExt;

use crate::level::{Level, Tile, TileType};
use crate::pos::Pos;

pub mod accretion;
pub mod loops;
pub mod rooms;

#[cfg(test)]
mod tests;

/// Width range of small/medium rooms
pub const ROOM_WIDTH: RangeInclusive<i32> = 3..=10;
/// Height range of small/medium rooms
pub const ROOM_HEIGHT: RangeInclusive<i32> = 3..=7;
/// Width range of a large hall (Brogue's `LARGE_HALL_MIN_WIDTH` is 15)
pub const LARGE_HALL_WIDTH: RangeInclusive<i32> = 15..=22;
/// Height range of a large hall
pub const LARGE_HALL_HEIGHT: RangeInclusive<i32> = 4..=8;
/// Chance that a room after the first is a large hall
pub const LARGE_HALL_CHANCE_PERCENT: u32 = 15;
/// How far (per axis) the first room's centre may be from the level centre
pub const FIRST_ROOM_MAX_CENTER_OFFSET: i32 = 3;
/// Number of cells outward from a door site that must be clear of the candidate
pub const DOOR_SITE_RAY_LENGTH: i32 = 10;
/// Chance that a candidate gets a hallway
pub const HALLWAY_CHANCE_PERCENT: u32 = 50;
/// Length range of a hallway running left or right
pub const HORIZONTAL_HALLWAY_LENGTH: RangeInclusive<i32> = 5..=15;
/// Length range of a hallway running up or down
pub const VERTICAL_HALLWAY_LENGTH: RangeInclusive<i32> = 2..=9;
/// Maximum number of rooms attached after the first
pub const MAX_ROOMS: usize = 35;
/// Maximum number of placement attempts
pub const MAX_PLACEMENT_ATTEMPTS: u32 = 35;
/// A wall is knocked through when its two sides are more than this many steps apart
pub const LOOP_MIN_DISTANCE: u32 = 20;
/// Chance that a doorway becomes a door rather than an open archway
pub const DOOR_CHANCE_PERCENT: u32 = 60;

/// What the generator did, for tests and debugging
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GenerationReport {
    /// Attachment points and loop openings, in creation order
    pub doorways: Vec<Pos>,
    /// Hallway tiles, in level coordinates
    pub hallway_tiles: Vec<Pos>,
    /// Number of placement attempts used
    pub placement_attempts: u32,
}

/// Runs the whole pipeline on `level`: walls, first room, accretion, loops, doors
///
/// * `level` (`&mut Level`) - The level to overwrite; its size is kept, everything else is replaced
/// * `rng` (`&mut GameRng`) - Seeded random number generator
///
/// # Panics
///
/// Panics if the level is too small to hold the largest large hall with a one-tile wall margin
/// on every side. That is a configuration bug, not a runtime condition.
pub fn generate(level: &mut Level, rng: &mut GameRng) -> GenerationReport {
    let min_width = *LARGE_HALL_WIDTH.end() + 2;
    let min_height = *LARGE_HALL_HEIGHT.end() + 2;
    assert!(
        level.width >= min_width,
        "levelgen::generate: level width {} is less than {min_width}",
        level.width
    );
    assert!(
        level.height >= min_height,
        "levelgen::generate: level height {} is less than {min_height}",
        level.height
    );

    level.fill_walls();
    accretion::carve_first_room(level, rng);
    let mut report = GenerationReport::default();
    accretion::attach_rooms(level, &mut report, rng);
    loops::add_loops(level, &mut report.doorways, rng);
    finish_doorways(level, &report.doorways, rng);
    report
}

/// Turns each doorway into a door with `DOOR_CHANCE_PERCENT` probability, leaving the rest as floor
///
/// Doorways are rolled in order, one roll each, and every doorway ends up with no room id.
///
/// * `level` (`&mut Level`) - The level being generated
/// * `doorways` (`&[Pos]`) - Every attachment-point doorway and loop opening
/// * `rng` (`&mut GameRng`) - Random number generator
fn finish_doorways(level: &mut Level, doorways: &[Pos], rng: &mut GameRng) {
    for &pos in doorways {
        let tile_type = if rng.random_ratio(DOOR_CHANCE_PERCENT, 100) {
            TileType::Door
        } else {
            TileType::Floor
        };
        level.set(
            pos,
            Tile {
                tile_type,
                room_id: None,
            },
        );
    }
}
