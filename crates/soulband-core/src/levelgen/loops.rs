//! Adding loops: knocking through walls whose two sides are far apart by walking distance.
//!
//! Accretion builds a tree of rooms with a single path between any two, which plays as a maze.
//! Following Brogue's `addLoops`, this pass punches a few extra doorways to create loops: for each
//! inner wall it measures the walking distance between the open tiles on opposite sides, and opens
//! the wall when that detour is longer than `LOOP_MIN_DISTANCE` (or there is no path at all). The
//! search is a breadth-first walk capped at the limit, so it never crosses the whole level, and
//! `walking_distance` is reused on its own elsewhere. Openings take effect immediately and walls
//! next to a new opening are rechecked, since an opening can only shorten distances.
//!
//! # Rules
//!
//! - `add_loops_long_u_gets_one_opening`               A long U-shaped corridor gets exactly one
//!                                                     opening, in the part of the dividing wall
//!                                                     that is more than `LOOP_MIN_DISTANCE` steps
//!                                                     across.
//! - `add_loops_short_u_gets_none`                     A U-shaped corridor whose longest crossing
//!                                                     is exactly `LOOP_MIN_DISTANCE` gets no
//!                                                     opening.
//! - `add_loops_two_parallel_candidates_opens_one`     Of two parallel qualifying walls, only one
//!                                                     is opened, because opening it brings the
//!                                                     other within the limit.
//! - `add_loops_rechecks_wall_whose_side_opens_later`  A wall whose far side only opens after it
//!                                                     was first visited is rechecked and then
//!                                                     opened.
//! - `walking_distance_straight_corridor`              Along a straight corridor the distance
//!                                                     equals the number of steps, and is zero to
//!                                                     the tile itself.
//! - `walking_distance_respects_limit`                 A path of exactly `max_distance` is found, a
//!                                                     tighter limit finds nothing, and a tile
//!                                                     reaches itself under any limit.
//! - `walking_distance_corridor_with_bend`             Distance counts cardinal steps around a bend
//!                                                     and through doors.
//! - `walking_distance_unreachable_is_none`            Walled-off tiles, wall goals, and off-map
//!                                                     goals all have no path.

use std::collections::VecDeque;

use crate::rng::GameRng;
use rand::seq::SliceRandom;

use super::LOOP_MIN_DISTANCE;
use crate::direction::Direction;
use crate::level::{Level, Tile, TileType};
use crate::pos::Pos;

/// Visits every non-border wall in random order, then rechecks the walls next to each new
/// opening, and opens a wall as a doorway when it has open tiles on two opposite sides that are
/// more than `LOOP_MIN_DISTANCE` steps apart
///
/// Like Brogue's `addLoops`: the horizontal pair (left/right) is tried before the vertical pair
/// (up/down), and the wall is opened at the first pair that qualifies. A pair with no path
/// between its two sides counts as far apart. Each opening becomes floor with no room id and is
/// written to the level straight away, so later distance checks walk through it. Only walls
/// are opened, and every tile inside a room's bounding box is floor, so openings never land
/// inside a room.
///
/// Unlike Brogue, a wall is checked again after one of its four neighbours opens, because that
/// neighbour may be the side it was missing when first visited. No other wall needs another
/// look: openings only ever shorten walking distances, so a wall turned down with both sides
/// open stays turned down. These rechecks go to the back of the queue, after the shuffled pass.
/// The loop ends because each opening turns a wall into floor for good and queues at most four
/// rechecks, and there are finitely many walls.
///
/// * `level` (`&mut Level`) - The level being generated (updated as openings are made)
/// * `doorways` (`&mut Vec<Pos>`) - Receives each new loop opening
/// * `rng` (`&mut GameRng`) - Random number generator (visit order)
pub fn add_loops(level: &mut Level, doorways: &mut Vec<Pos>, rng: &mut GameRng) {
    let mut order: Vec<Pos> = level
        .positions()
        .filter(|&pos| is_inner_wall(level, pos))
        .collect();
    order.shuffle(rng);
    let mut queue = VecDeque::from(order);

    let opening = Tile {
        tile_type: TileType::Floor,
        room_id: None,
    };
    while let Some(pos) = queue.pop_front() {
        // A recheck may name a wall that has been opened since it was queued
        if is_inner_wall(level, pos) && has_far_apart_sides(level, pos) {
            level.set(pos, opening);
            doorways.push(pos);
            queue.extend(
                Direction::CARDINALS
                    .iter()
                    .map(|&dir| pos.step(dir, 1))
                    .filter(|&next| is_inner_wall(level, next)),
            );
        }
    }
}

/// Returns whether `pos` is a wall outside the map border (a tile `add_loops` may open)
///
/// * `level` (`&Level`) - The level being generated
/// * `pos` (`Pos`) - The tile to check
fn is_inner_wall(level: &Level, pos: Pos) -> bool {
    !level.is_border(pos) && level.get(pos).map(|tile| tile.tile_type) == Some(TileType::Wall)
}

/// Returns whether `pos` has open tiles on two opposite sides more than `LOOP_MIN_DISTANCE` steps apart
///
/// The left/right pair is checked before the up/down pair. Two open sides with no path between
/// them count as far apart.
///
/// * `level` (`&Level`) - The level being generated
/// * `pos` (`Pos`) - The wall to check
fn has_far_apart_sides(level: &Level, pos: Pos) -> bool {
    let pairs = [
        (Direction::Left, Direction::Right),
        (Direction::Up, Direction::Down),
    ];
    pairs.iter().any(|&(a, b)| {
        let (side_a, side_b) = (pos.step(a, 1), pos.step(b, 1));
        // `None` covers both "farther than the limit" and "no path at all"; both count as far
        // apart. Capping the search at the limit means a candidate never walks the whole level.
        level.is_passable(side_a)
            && level.is_passable(side_b)
            && walking_distance(level, side_a, side_b, LOOP_MIN_DISTANCE).is_none()
    })
}

/// Returns the number of cardinal steps over open tiles on the shortest path, or `None` if there
/// is no path of at most `max_distance` steps
///
/// A breadth-first search from `from` that stops as soon as it reaches `to`, or once every tile
/// within `max_distance` steps has been visited. So a caller that only needs to know whether two
/// tiles are close never searches farther than that (pass `u32::MAX` for no limit). Only open
/// tiles (floor or door) are walked; if either end is not open, there is no path and the result
/// is `None`. The distance from a tile to itself is `Some(0)`.
///
/// A* isn't used because the main caller (`add_loops`) asks about two tiles on either side of a
/// wall: they're 2 apart in a straight line but only interesting when the walk is much longer, so
/// A*'s straight-line estimate would barely narrow the search.
///
/// * `level` (`&Level`) - The level to walk
/// * `from` (`Pos`) - Start tile (must be open)
/// * `to` (`Pos`) - Goal tile
/// * `max_distance` (`u32`) - Longest path worth finding, in steps
pub fn walking_distance(level: &Level, from: Pos, to: Pos, max_distance: u32) -> Option<u32> {
    if !level.is_passable(from) || !level.is_passable(to) {
        return None;
    }
    if from == to {
        return Some(0);
    }

    let mut visited = vec![false; level.tiles.len()];
    visited[level.idx(from)?] = true;
    let mut queue = VecDeque::from([(from, 0)]);

    while let Some((pos, distance)) = queue.pop_front() {
        // Tiles come out in order of distance, so once one is at the limit, every path still
        // to be found would be longer than `max_distance`.
        if distance >= max_distance {
            return None;
        }
        for dir in Direction::CARDINALS {
            let next = pos.step(dir, 1);
            if !level.is_passable(next) {
                continue;
            }
            if next == to {
                return Some(distance + 1);
            }
            // `is_passable` is only true on the map, so `idx` is always `Some` here.
            let Some(i) = level.idx(next) else { continue };
            if !visited[i] {
                visited[i] = true;
                queue.push_back((next, distance + 1));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    /// Seeds to run each `add_loops` fixture with, so results don't hinge on one shuffle order
    const SEEDS: std::ops::Range<u64> = 0..16;

    /// `max_distance` for `walking_distance` when a test wants the exact distance
    const NO_LIMIT: u32 = u32::MAX;

    /// U-shaped corridor 14 tiles long: the arms are joined at x = 1, and crossing the middle
    /// wall at column x is 2x steps, so x = 11..=14 is more than `LOOP_MIN_DISTANCE`
    const LONG_U: [&str; 5] = [
        "################",
        "#..............#",
        "#.##############",
        "#..............#",
        "################",
    ];

    /// U-shaped corridor 10 tiles long: the farthest crossing (x = 10) is exactly
    /// `LOOP_MIN_DISTANCE` steps, which is not enough
    const SHORT_U: [&str; 5] = [
        "############",
        "#..........#",
        "#.##########",
        "#..........#",
        "############",
    ];

    /// Two corridors joined at x = 1 and separated by a two-thick wall, except at notches
    /// x = 10 (22 steps across) and x = 16 (34 steps across). Opening either notch leaves the
    /// other only 16 steps across.
    const TWO_NOTCHES: [&str; 6] = [
        "###################",
        "#.................#",
        "#.#################",
        "#.########.#####.##",
        "#.................#",
        "###################",
    ];

    /// A U-shaped corridor whose only far crossing is `CHAIN_FIRST` (22 steps), with
    /// `CHAIN_SECOND` just to its right. `CHAIN_SECOND` starts with wall on its left and above
    /// and below, so it can't qualify until `CHAIN_FIRST` opens. Then its left/right sides are
    /// 44 steps apart around the ring through the bottom corridor.
    const CHAIN: [&str; 8] = [
        "######################",
        "#...........##########",
        "#.###########........#",
        "#...........########.#",
        "#.##################.#",
        "#.##################.#",
        "#....................#",
        "######################",
    ];
    /// The wall in `CHAIN` that qualifies from the start
    const CHAIN_FIRST: Pos = Pos { x: 11, y: 2 };
    /// The wall in `CHAIN` that only qualifies once `CHAIN_FIRST` is open
    const CHAIN_SECOND: Pos = Pos { x: 12, y: 2 };

    /// Runs `add_loops` on a fixture with each seed and checks it makes exactly one opening
    ///
    /// The opening must be one of `candidates`, be listed as the only doorway, be floor with
    /// no room id, and be the only tile that changed.
    ///
    /// * `rows` (`&[&str]`) - The fixture map
    /// * `candidates` (`&[Pos]`) - Walls any one of which may be the opening
    fn assert_one_opening_among(rows: &[&str], candidates: &[Pos]) {
        for seed in SEEDS {
            let mut level = Level::from_ascii(rows);
            let mut doorways = Vec::new();
            add_loops(&mut level, &mut doorways, &mut GameRng::seed_from_u64(seed));

            assert_eq!(doorways.len(), 1, "seed {seed}:\n{}", level.to_ascii());
            let opened = doorways[0];
            assert!(
                candidates.contains(&opened),
                "seed {seed}: opened {opened:?}, expected one of {candidates:?}"
            );
            let mut expected = Level::from_ascii(rows);
            expected.set(
                opened,
                Tile {
                    tile_type: TileType::Floor,
                    room_id: None,
                },
            );
            assert_eq!(level.tiles, expected.tiles, "seed {seed}");
        }
    }

    /// A long U-shaped corridor gets exactly one opening, in the part of the wall that is far enough
    #[test]
    fn add_loops_long_u_gets_one_opening() {
        let level = Level::from_ascii(&LONG_U);
        assert_eq!(
            walking_distance(&level, Pos::new(11, 1), Pos::new(11, 3), NO_LIMIT),
            Some(22)
        );
        let candidates: Vec<Pos> = (11..=14).map(|x| Pos::new(x, 2)).collect();
        assert_one_opening_among(&LONG_U, &candidates);
    }

    /// A short U-shaped corridor, whose longest crossing is exactly the limit, gets no opening
    #[test]
    fn add_loops_short_u_gets_none() {
        let level = Level::from_ascii(&SHORT_U);
        assert_eq!(
            walking_distance(&level, Pos::new(10, 1), Pos::new(10, 3), NO_LIMIT),
            Some(LOOP_MIN_DISTANCE)
        );
        for seed in SEEDS {
            let mut level = Level::from_ascii(&SHORT_U);
            let mut doorways = Vec::new();
            add_loops(&mut level, &mut doorways, &mut GameRng::seed_from_u64(seed));
            assert!(doorways.is_empty(), "seed {seed}: opened {doorways:?}");
            assert_eq!(
                level.tiles,
                Level::from_ascii(&SHORT_U).tiles,
                "seed {seed}"
            );
        }
    }

    /// Of two parallel candidate walls, only the first opened is used, because it makes the other short
    #[test]
    fn add_loops_two_parallel_candidates_opens_one() {
        let level = Level::from_ascii(&TWO_NOTCHES);
        let (near, far) = (Pos::new(10, 2), Pos::new(16, 2));
        for wall in [near, far] {
            let distance = walking_distance(
                &level,
                wall.step(Direction::Up, 1),
                wall.step(Direction::Down, 1),
                NO_LIMIT,
            );
            assert!(
                distance.is_some_and(|d| d > LOOP_MIN_DISTANCE),
                "{wall:?}: {distance:?}"
            );
        }
        assert_one_opening_among(&TWO_NOTCHES, &[near, far]);
    }

    /// A wall whose side only opens after it was visited is checked again and opened
    #[test]
    fn add_loops_rechecks_wall_whose_side_opens_later() {
        let level = Level::from_ascii(&CHAIN);
        // At the start only `CHAIN_FIRST` has two open opposite sides
        assert!(!level.is_passable(CHAIN_SECOND.step(Direction::Left, 1)));
        assert!(!level.is_passable(CHAIN_SECOND.step(Direction::Up, 1)));
        assert!(!level.is_passable(CHAIN_SECOND.step(Direction::Down, 1)));

        let mut first_only = Level::from_ascii(&CHAIN);
        first_only.set(
            CHAIN_FIRST,
            Tile {
                tile_type: TileType::Floor,
                room_id: None,
            },
        );
        assert_eq!(
            walking_distance(
                &first_only,
                CHAIN_SECOND.step(Direction::Left, 1),
                CHAIN_SECOND.step(Direction::Right, 1),
                NO_LIMIT,
            ),
            Some(44)
        );

        let mut expected = first_only;
        expected.set(
            CHAIN_SECOND,
            Tile {
                tile_type: TileType::Floor,
                room_id: None,
            },
        );

        for seed in SEEDS {
            let mut level = Level::from_ascii(&CHAIN);
            let mut doorways = Vec::new();
            add_loops(&mut level, &mut doorways, &mut GameRng::seed_from_u64(seed));
            assert_eq!(
                doorways,
                [CHAIN_FIRST, CHAIN_SECOND],
                "seed {seed}:\n{}",
                level.to_ascii()
            );
            assert_eq!(level.tiles, expected.tiles, "seed {seed}");
        }
    }

    /// A straight corridor is as long as the number of steps along it
    #[test]
    fn walking_distance_straight_corridor() {
        let level = Level::from_ascii(&["#######", "#.....#", "#######"]);
        let (start, end) = (Pos::new(1, 1), Pos::new(5, 1));
        assert_eq!(walking_distance(&level, start, end, NO_LIMIT), Some(4));
        assert_eq!(walking_distance(&level, end, start, NO_LIMIT), Some(4));
        assert_eq!(walking_distance(&level, start, start, NO_LIMIT), Some(0));
    }

    /// A path exactly `max_distance` long is found; one step shorter a limit finds nothing
    #[test]
    fn walking_distance_respects_limit() {
        let level = Level::from_ascii(&["#######", "#.....#", "#######"]);
        let (start, end) = (Pos::new(1, 1), Pos::new(5, 1));
        assert_eq!(walking_distance(&level, start, end, 4), Some(4));
        assert_eq!(walking_distance(&level, start, end, 3), None);
        assert_eq!(walking_distance(&level, start, end, 0), None);
        // A tile is always 0 steps from itself, whatever the limit
        assert_eq!(walking_distance(&level, start, start, 0), Some(0));
    }

    /// A corridor with a bend counts cardinal steps around the corner, through doors too
    #[test]
    fn walking_distance_corridor_with_bend() {
        let level = Level::from_ascii(&[
            "######", //
            "#...##", //
            "###+##", //
            "###..#", //
            "######", //
        ]);
        // (1,1) -> (3,1): 2 steps; down through the door to (3,3): 2 steps; right to (4,3): 1 step
        assert_eq!(
            walking_distance(&level, Pos::new(1, 1), Pos::new(4, 3), NO_LIMIT),
            Some(5)
        );
    }

    /// Two open areas separated by wall have no path, and walls are never reachable
    #[test]
    fn walking_distance_unreachable_is_none() {
        let level = Level::from_ascii(&["#######", "#..#..#", "#######"]);
        assert_eq!(
            walking_distance(&level, Pos::new(1, 1), Pos::new(5, 1), NO_LIMIT),
            None
        );
        // The wall between them is not a valid goal, nor is an off-map position
        assert_eq!(
            walking_distance(&level, Pos::new(1, 1), Pos::new(3, 1), NO_LIMIT),
            None
        );
        assert_eq!(
            walking_distance(&level, Pos::new(1, 1), Pos::new(-1, 1), NO_LIMIT),
            None
        );
    }
}
