//! Placing rooms on the real level: the first room, and accretion of candidates.
//!
//! `carve_first_room` drops a large hall near the level centre to start. `attach_rooms` then
//! repeatedly designs a candidate (see `rooms`) and tries to graft it on at an attachment point:
//! a wall with exactly one open neighbour. The candidate's matching door site is lined up with
//! that point and, if `cells_fit_at` says the whole room plus a one-tile solid margin lands on
//! bare wall, it is carved and the attachment point becomes a doorway. This follows Brogue's
//! accretion (`attachRooms`/`roomFitsAt`): one shuffled scan of the map is reused for every
//! attempt, so placement depends only on the RNG. Doorways stay plain floor here; `generate`
//! decides later which become doors.
//!
//! # Rules
//!
//! - `carve_room_floors_rect_and_records_room`          `carve_room` floors exactly the rect with a
//!                                                      new id and records a matching room, and the
//!                                                      next room gets the next id.
//! - `first_room_fits_smallest_level`                   On the smallest allowed level the first
//!                                                      room is a large hall inside the one-tile
//!                                                      wall margin and near the centre.
//! - `attachment_facing_one_open_side`                  A wall with one open neighbour is an
//!                                                      attachment point facing away from it.
//! - `attachment_facing_two_open_sides_is_none`         A wall between two open tiles is not an
//!                                                      attachment point.
//! - `attachment_facing_off_map_is_none`                A border wall whose outward tile is off the
//!                                                      map is not an attachment point.
//! - `candidate_fits_on_empty_wall`                     A candidate fits anywhere in solid wall
//!                                                      that keeps every cell's 3x3 surroundings on
//!                                                      the map.
//! - `candidate_fails_when_touching_open_space`         A candidate that overlaps or touches an
//!                                                      open tile, even diagonally, does not fit.
//! - `candidate_fails_off_map`                          A candidate with a cell on the border, or
//!                                                      whose neighbours leave the map, does not
//!                                                      fit.
//! - `carve_candidate_carves_room_hallway_and_doorway`  `carve_candidate` shifts the room and
//!                                                      hallway, opens the doorway as id-less
//!                                                      floor, and records both.
//! - `attach_rooms_attaches_rooms_through_doorways`     On a default-size level accretion uses
//!                                                      every attempt and adds one id-less floor
//!                                                      doorway per attached room.

use crate::rng::GameRng;
use rand::seq::SliceRandom;
use rand::RngExt;

use super::rooms::{design_candidate, single_open_side_facing, Candidate};
use super::{
    GenerationReport, FIRST_ROOM_MAX_CENTER_OFFSET, HALLWAY_CHANCE_PERCENT, LARGE_HALL_HEIGHT,
    LARGE_HALL_WIDTH, MAX_PLACEMENT_ATTEMPTS, MAX_ROOMS,
};
use crate::direction::Direction;
use crate::level::{
    GeometricShape, Level, Rect, Room, RoomId, RoomShape, RoomTheme, Tile, TileType,
};
use crate::pos::Pos;

/// Carves the first room: a large hall whose centre is within `FIRST_ROOM_MAX_CENTER_OFFSET`
/// (per axis) of the level centre, kept one wall away from the border
///
/// The level must be big enough for the largest large hall plus a one-tile margin on every
/// side; `generate` checks this before calling.
///
/// * `level` (`&mut Level`) - The level being generated
/// * `rng` (`&mut GameRng`) - Random number generator
pub fn carve_first_room(level: &mut Level, rng: &mut GameRng) {
    let width = rng.random_range(LARGE_HALL_WIDTH);
    let height = rng.random_range(LARGE_HALL_HEIGHT);

    let level_center = Rect {
        x: 0,
        y: 0,
        width: level.width,
        height: level.height,
    }
    .center();
    let offset = -FIRST_ROOM_MAX_CENTER_OFFSET..=FIRST_ROOM_MAX_CENTER_OFFSET;
    let center_x = level_center.x + rng.random_range(offset.clone());
    let center_y = level_center.y + rng.random_range(offset);

    // Clamp so there is at least one wall between the room and the border. Clamping only moves
    // the room towards the level centre, and the size check in `generate` means the clamped
    // centre is never further from the level centre than the one picked above.
    let rect = Rect {
        x: (center_x - width / 2).clamp(1, level.width - 1 - width),
        y: (center_y - height / 2).clamp(1, level.height - 1 - height),
        width,
        height,
    };
    carve_room(level, rect);
}

/// Carves `rect` as floor belonging to a new rectangle room, and returns the new room's id
///
/// The room gets the next id (its index in `level.rooms`), shape `Geometric(Rectangle)`, and
/// theme `Normal`.
///
/// * `level` (`&mut Level`) - The level being generated
/// * `rect` (`Rect`) - The room's tiles; must be on the map
fn carve_room(level: &mut Level, rect: Rect) -> RoomId {
    let id = level.rooms.len();
    let floor = Tile {
        tile_type: TileType::Floor,
        room_id: Some(id),
    };
    for pos in rect.positions() {
        level.set(pos, floor);
    }
    level.rooms.push(Room {
        id,
        shape: RoomShape::Geometric(GeometricShape::Rectangle),
        theme: RoomTheme::Normal,
        bounding_box: rect,
    });
    id
}

/// Runs placement attempts until `MAX_ROOMS` rooms are attached or `MAX_PLACEMENT_ATTEMPTS` are used
///
/// Like Brogue's `attachRooms`: every map position is shuffled once, and that order is reused for
/// every attempt. Each attempt rolls `HALLWAY_CHANCE_PERCENT`, designs a candidate, and walks the
/// order. At each attachment point facing `f`, the candidate's door site facing `f.opposite()` (if
/// any) is lined up with it; the first position where the candidate fits is carved, with the
/// attachment point as the doorway. A candidate that fits nowhere is discarded, and the attempt
/// still counts.
///
/// * `level` (`&mut Level`) - The level being generated
/// * `report` (`&mut GenerationReport`) - Collects doorways, hallway tiles, and the attempt count
/// * `rng` (`&mut GameRng`) - Random number generator
pub fn attach_rooms(level: &mut Level, report: &mut GenerationReport, rng: &mut GameRng) {
    let mut order: Vec<Pos> = level.positions().collect();
    order.shuffle(rng);

    let mut attached = 0;
    for _ in 0..MAX_PLACEMENT_ATTEMPTS {
        if attached >= MAX_ROOMS {
            break;
        }
        report.placement_attempts += 1;

        let wants_hallway = rng.random_ratio(HALLWAY_CHANCE_PERCENT, 100);
        let candidate = design_candidate(level.width, level.height, wants_hallway, rng);
        let cells: Vec<Pos> = candidate.open_cells().collect();

        let placement = order.iter().find_map(|&pos| {
            let facing = attachment_facing(level, pos)?;
            let site = candidate.door_site(facing.opposite())?;
            let offset = pos.offset_from(site.pos);
            cells_fit_at(level, cells.iter().copied(), offset).then_some((pos, offset))
        });
        if let Some((doorway, offset)) = placement {
            carve_candidate(level, &candidate, offset, doorway, report);
            attached += 1;
        }
    }
}

/// Carves the candidate's room (with a new room id) and hallway into the level, and opens the doorway
///
/// Hallway cells and the doorway become floor with no room id. The doorway stays floor until
/// `finish_doorways` decides whether it becomes a door.
///
/// * `level` (`&mut Level`) - The level being generated
/// * `candidate` (`&Candidate`) - The candidate that fits at `offset`
/// * `offset` (`Pos`) - Scratch-to-level translation
/// * `doorway` (`Pos`) - The attachment point to open
/// * `report` (`&mut GenerationReport`) - Records the doorway and hallway tiles
fn carve_candidate(
    level: &mut Level,
    candidate: &Candidate,
    offset: Pos,
    doorway: Pos,
    report: &mut GenerationReport,
) {
    let shift = |pos: Pos| Pos::new(pos.x + offset.x, pos.y + offset.y);
    let corridor_floor = Tile {
        tile_type: TileType::Floor,
        room_id: None,
    };

    let room = shift(Pos::new(candidate.room.x, candidate.room.y));
    carve_room(
        level,
        Rect {
            x: room.x,
            y: room.y,
            ..candidate.room
        },
    );
    for &cell in &candidate.hallway {
        let pos = shift(cell);
        level.set(pos, corridor_floor);
        report.hallway_tiles.push(pos);
    }
    level.set(doorway, corridor_floor);
    report.doorways.push(doorway);
}

/// Returns the attachment point's outward direction, or `None` if `pos` is not an attachment point
///
/// An attachment point is a wall with exactly one open cardinal neighbour; it faces away from
/// that neighbour, and the tile beyond it in that direction must be on the map.
///
/// * `level` (`&Level`) - The level being generated
/// * `pos` (`Pos`) - The wall tile to test
pub fn attachment_facing(level: &Level, pos: Pos) -> Option<Direction> {
    single_open_side_facing(pos, |p| level.in_bounds(p), |p| level.is_passable(p))
}

/// Returns true if every cell in `cells`, shifted by `offset`, and all 8 neighbours of each such
/// cell, are on the map and not open
///
/// Like Brogue's `roomFitsAt`: the 3x3 block around each shifted cell must be on the map and
/// solid, so a placed candidate never overlaps or touches existing open tiles (even diagonally)
/// and always keeps a wall between itself and the border. `attach_rooms` collects a candidate's
/// open cells once (`Candidate::open_cells`) and passes them in, so it doesn't rescan the whole
/// scratch grid for every attachment point it tries.
///
/// * `level` (`&Level`) - The level being generated
/// * `cells` (`impl IntoIterator<Item = Pos>`) - Open cells in scratch coordinates
/// * `offset` (`Pos`) - Scratch-to-level translation
pub(super) fn cells_fit_at(
    level: &Level,
    cells: impl IntoIterator<Item = Pos>,
    offset: Pos,
) -> bool {
    cells.into_iter().all(|cell| {
        let shifted = Pos::new(cell.x + offset.x, cell.y + offset.y);
        std::iter::once(shifted)
            .chain(Direction::ALL.map(|dir| shifted.step(dir, 1)))
            .all(|pos| level.in_bounds(pos) && !level.is_passable(pos))
    })
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;

    use super::*;

    /// `carve_room` floors exactly the rect with the new id and records a matching room
    #[test]
    fn carve_room_floors_rect_and_records_room() {
        let mut level = Level::new(10, 6);
        let rect = Rect {
            x: 2,
            y: 1,
            width: 3,
            height: 2,
        };

        assert_eq!(carve_room(&mut level, rect), 0);
        assert_eq!(
            level.to_ascii(),
            "##########\n\
             ##...#####\n\
             ##...#####\n\
             ##########\n\
             ##########\n\
             ##########\n"
        );
        for pos in level.positions() {
            let expected = rect.contains(pos).then_some(0);
            assert_eq!(level.get(pos).unwrap().room_id, expected, "{pos:?}");
        }
        assert_eq!(
            level.rooms,
            vec![Room {
                id: 0,
                shape: RoomShape::Geometric(GeometricShape::Rectangle),
                theme: RoomTheme::Normal,
                bounding_box: rect,
            }]
        );

        // A second room gets the next id.
        let second = Rect {
            x: 6,
            y: 3,
            width: 2,
            height: 2,
        };
        assert_eq!(carve_room(&mut level, second), 1);
        assert_eq!(level.rooms[1].id, 1);
        assert_eq!(level.get(Pos::new(6, 3)).unwrap().room_id, Some(1));
    }

    /// On the smallest allowed level the first room stays inside the wall margin and near the centre
    #[test]
    fn first_room_fits_smallest_level() {
        let width = *LARGE_HALL_WIDTH.end() + 2;
        let height = *LARGE_HALL_HEIGHT.end() + 2;
        for seed in 0..50 {
            let mut level = Level::new(width, height);
            carve_first_room(&mut level, &mut GameRng::seed_from_u64(seed));

            assert_eq!(level.rooms.len(), 1, "seed {seed}");
            let rect = level.rooms[0].bounding_box;
            assert!(
                LARGE_HALL_WIDTH.contains(&rect.width),
                "seed {seed}: {rect:?}"
            );
            assert!(
                LARGE_HALL_HEIGHT.contains(&rect.height),
                "seed {seed}: {rect:?}"
            );
            assert!(rect.x >= 1 && rect.y >= 1, "seed {seed}: {rect:?}");
            assert!(
                rect.right() <= width - 2 && rect.bottom() <= height - 2,
                "seed {seed}: {rect:?}"
            );

            let center = rect.center();
            assert!(
                (center.x - width / 2).abs() <= FIRST_ROOM_MAX_CENTER_OFFSET
                    && (center.y - height / 2).abs() <= FIRST_ROOM_MAX_CENTER_OFFSET,
                "seed {seed}: {rect:?}"
            );
        }
    }

    /// A wall with one open neighbour faces away from it
    #[test]
    fn attachment_facing_one_open_side() {
        let level = Level::from_ascii(&["#####", "#####", "##.##", "#####", "#####"]);
        let cases = [
            (Pos::new(2, 1), Direction::Up),
            (Pos::new(2, 3), Direction::Down),
            (Pos::new(1, 2), Direction::Left),
            (Pos::new(3, 2), Direction::Right),
        ];
        for (pos, expected) in cases {
            assert_eq!(attachment_facing(&level, pos), Some(expected), "{pos:?}");
        }
    }

    /// A wall between two open tiles is not an attachment point
    #[test]
    fn attachment_facing_two_open_sides_is_none() {
        let level = Level::from_ascii(&["#####", "#.#.#", "#####"]);
        assert_eq!(attachment_facing(&level, Pos::new(2, 1)), None);
    }

    /// A border wall whose outward tile would be off the map is not an attachment point
    #[test]
    fn attachment_facing_off_map_is_none() {
        let level = Level::from_ascii(&["###", "#.#", "###"]);
        for pos in [
            Pos::new(1, 0),
            Pos::new(1, 2),
            Pos::new(0, 1),
            Pos::new(2, 1),
        ] {
            assert_eq!(attachment_facing(&level, pos), None, "{pos:?}");
        }
    }

    /// Builds a 5x5 scratch candidate whose only open cells are (1, 1) and (2, 1)
    fn two_cell_candidate() -> Candidate {
        let mut candidate = Candidate::new(5, 5);
        candidate.set_open(Pos::new(1, 1));
        candidate.set_open(Pos::new(2, 1));
        candidate
    }

    /// Returns true if `candidate`'s open cells fit at `offset`
    ///
    /// * `level` (`&Level`) - The level
    /// * `candidate` (`&Candidate`) - The candidate room
    /// * `offset` (`Pos`) - Scratch-to-level translation
    fn fits_at(level: &Level, candidate: &Candidate, offset: Pos) -> bool {
        cells_fit_at(level, candidate.open_cells(), offset)
    }

    /// A candidate fits anywhere in solid wall that keeps its 3x3 surroundings on the map
    #[test]
    fn candidate_fits_on_empty_wall() {
        let level = Level::new(7, 5);
        let candidate = two_cell_candidate();
        for offset in [Pos::new(0, 0), Pos::new(3, 2), Pos::new(1, 1)] {
            assert!(fits_at(&level, &candidate, offset), "{offset:?}");
        }
    }

    /// Overlapping or touching an open tile, even diagonally, is rejected
    #[test]
    fn candidate_fails_when_touching_open_space() {
        let level = Level::from_ascii(&[
            "#######", "#######", "#######", "#######", "#####.#", "#######",
        ]);
        let candidate = two_cell_candidate();
        // Cells land on (2, 3) and (3, 3): the floor at (5, 4) is two columns away
        assert!(fits_at(&level, &candidate, Pos::new(1, 2)));
        // Cells land on (3, 3) and (4, 3): (5, 4) is a diagonal neighbour of (4, 3)
        assert!(!fits_at(&level, &candidate, Pos::new(2, 2)));
        // Cells land on (4, 3) and (5, 3): (5, 4) is directly below (5, 3)
        assert!(!fits_at(&level, &candidate, Pos::new(3, 2)));
        // Cells land on (4, 4) and (5, 4): overlaps the floor tile
        assert!(!fits_at(&level, &candidate, Pos::new(3, 3)));
    }

    /// A cell on the border, or one whose neighbours would leave the map, is rejected
    #[test]
    fn candidate_fails_off_map() {
        let level = Level::new(7, 5);
        let candidate = two_cell_candidate();
        for offset in [
            Pos::new(-1, 0), // cells on the left border column
            Pos::new(0, -1), // cells on the top border row
            Pos::new(4, 0),  // right cell on the right border column
            Pos::new(0, 3),  // cells on the bottom border row
            Pos::new(5, 0),  // right cell off the map
            Pos::new(-5, 0), // both cells off the map
        ] {
            assert!(!fits_at(&level, &candidate, offset), "{offset:?}");
        }
    }

    /// `carve_candidate` shifts the room and hallway, opens the doorway, and records both
    #[test]
    fn carve_candidate_carves_room_hallway_and_doorway() {
        let mut level = Level::new(8, 5);
        let mut candidate = Candidate::new(8, 5);
        candidate.room = Rect {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        };
        candidate.hallway = vec![Pos::new(3, 1), Pos::new(4, 1)];
        for pos in candidate.room.positions().chain(candidate.hallway.clone()) {
            candidate.set_open(pos);
        }
        let mut report = GenerationReport::default();

        carve_candidate(
            &mut level,
            &candidate,
            Pos::new(1, 1),
            Pos::new(6, 2),
            &mut report,
        );

        assert_eq!(
            level.to_ascii(),
            "########\n\
             ########\n\
             ##.....#\n\
             ##..####\n\
             ########\n"
        );
        let room = Rect {
            x: 2,
            y: 2,
            width: 2,
            height: 2,
        };
        assert_eq!(level.rooms.len(), 1);
        assert_eq!(level.rooms[0].bounding_box, room);
        for pos in level.positions() {
            let expected = room.contains(pos).then_some(0);
            assert_eq!(level.get(pos).unwrap().room_id, expected, "{pos:?}");
        }
        assert_eq!(report.hallway_tiles, vec![Pos::new(4, 2), Pos::new(5, 2)]);
        assert_eq!(report.doorways, vec![Pos::new(6, 2)]);
    }

    /// On a default-size level, accretion uses every attempt and adds one doorway per attached room
    #[test]
    fn attach_rooms_attaches_rooms_through_doorways() {
        for seed in 0..5 {
            let mut level = Level::default_size();
            let mut rng = GameRng::seed_from_u64(seed);
            carve_first_room(&mut level, &mut rng);
            let mut report = GenerationReport::default();
            attach_rooms(&mut level, &mut report, &mut rng);

            let map = level.to_ascii();
            // MAX_ROOMS equals MAX_PLACEMENT_ATTEMPTS, so the attempt limit always ends the loop
            assert_eq!(
                report.placement_attempts, MAX_PLACEMENT_ATTEMPTS,
                "seed {seed}\n{map}"
            );
            assert!(
                level.rooms.len() > 1,
                "seed {seed}: no rooms attached\n{map}"
            );
            assert_eq!(
                report.doorways.len(),
                level.rooms.len() - 1,
                "seed {seed}\n{map}"
            );
            for &doorway in &report.doorways {
                let tile = level.get(doorway).unwrap();
                assert!(
                    tile.tile_type == TileType::Floor && tile.room_id.is_none(),
                    "seed {seed}: doorway {doorway:?} is {tile:?}\n{map}"
                );
            }
        }
    }
}
