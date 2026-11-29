//! Designing candidate rooms on a scratch grid (Brogue's "hyperspace") before they are placed.
//!
//! A `Candidate` is a room (and optional hallway) drawn on its own level-sized grid, away from the
//! real map. Working on a blank grid first means the shape, its door sites, and any hallway can be
//! chosen without worrying about what is already carved; accretion then slides the finished
//! candidate around the real level looking for a fit. `design_candidate` centres a room, picks at
//! most one door site per cardinal (a wall cell with a single open neighbour and a clear outward
//! ray), and may bolt on a straight hallway, mirroring Brogue's room-design step. Door sites and
//! attachment points share one predicate, `single_open_side_facing`, so both ends agree on what a
//! doorway looks like.
//!
//! # Rules
//!
//! - `one_open_side_faces_away_from_it`        A wall with exactly one open cardinal neighbour
//!                                             faces away from it, in every cardinal direction.
//! - `two_open_sides_is_none`                  A wall with two open sides, whether opposite or
//!                                             adjacent, has no single facing.
//! - `open_cell_is_none`                       An open cell is never a door site.
//! - `facing_off_the_grid_is_none`             A wall whose outward cell is off the grid has no
//!                                             facing; one wall further in it does.
//! - `new_candidate_has_no_open_cells`         A fresh candidate has no open cells, no hallway, and
//!                                             no door sites.
//! - `is_open_is_false_off_grid`               `is_open` is false for any off-grid position even
//!                                             when every on-grid cell is open.
//! - `open_cells_and_door_site_lookup`         `open_cells` lists open cells row by row and
//!                                             `door_site` finds a site by its facing.
//! - `design_candidate_centres_one_open_room`  Without a hallway the room is centred within one
//!                                             cell, is the only open area, carries a door site on
//!                                             each side, and is small/medium or large-hall sized,
//!                                             with large halls a minority.
//! - `wants_hallway_switches_the_hallway`      On a default-size grid `wants_hallway = false` never
//!                                             adds a hallway and `true` always does.
//! - `door_site_ray_must_clear_the_candidate`  A door site whose outward ray re-enters the
//!                                             candidate within `DOOR_SITE_RAY_LENGTH` cells is
//!                                             skipped.

use crate::rng::GameRng;
use rand::seq::SliceRandom;
use rand::RngExt;

use super::{
    DOOR_SITE_RAY_LENGTH, HORIZONTAL_HALLWAY_LENGTH, LARGE_HALL_CHANCE_PERCENT, LARGE_HALL_HEIGHT,
    LARGE_HALL_WIDTH, ROOM_HEIGHT, ROOM_WIDTH, VERTICAL_HALLWAY_LENGTH,
};
use crate::direction::Direction;
use crate::level::Rect;
use crate::pos::Pos;

/// A possible doorway on a candidate: a closed scratch cell and the way it faces out of the candidate
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DoorSite {
    /// The closed scratch cell that would become the doorway
    pub pos: Pos,
    /// The direction pointing out of the candidate from `pos`
    pub facing: Direction,
}

/// A room (and optional hallway) designed on its own scratch grid before being placed
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    /// Scratch grid width (the level width)
    pub width: i32,
    /// Scratch grid height (the level height)
    pub height: i32,
    /// Row-major; true = floor of the room or hallway
    open: Vec<bool>,
    /// The room, in scratch coordinates
    pub room: Rect,
    /// Hallway cells in scratch coordinates, ordered from the room outwards
    pub hallway: Vec<Pos>,
    /// At most one door site per facing
    pub door_sites: Vec<DoorSite>,
}

impl Candidate {
    /// Creates an all-closed scratch grid with an empty room, no hallway, and no door sites
    ///
    /// * `width` (`i32`) - Scratch grid width (the level width)
    /// * `height` (`i32`) - Scratch grid height (the level height)
    pub fn new(width: i32, height: i32) -> Self {
        Candidate {
            width,
            height,
            open: vec![false; (width.max(0) * height.max(0)) as usize],
            room: Rect {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
            },
            hallway: Vec::new(),
            door_sites: Vec::new(),
        }
    }

    /// Returns true if `pos` is on the scratch grid
    ///
    /// * `pos` (`Pos`) - The position to check
    pub fn in_bounds(&self, pos: Pos) -> bool {
        pos.x >= 0 && pos.x < self.width && pos.y >= 0 && pos.y < self.height
    }

    /// Converts a scratch position into an index into `open`, or `None` if it's off the grid
    ///
    /// * `pos` (`Pos`) - The position to convert
    fn idx(&self, pos: Pos) -> Option<usize> {
        self.in_bounds(pos)
            .then(|| (pos.y * self.width + pos.x) as usize)
    }

    /// Returns true if `pos` is on the scratch grid and is floor of the room or hallway
    ///
    /// * `pos` (`Pos`) - The position to check
    pub fn is_open(&self, pos: Pos) -> bool {
        self.idx(pos).is_some_and(|i| self.open[i])
    }

    /// Marks `pos` as open; panics if `pos` is off the scratch grid (a generator bug)
    ///
    /// * `pos` (`Pos`) - The cell to open
    pub(super) fn set_open(&mut self, pos: Pos) {
        let i = self
            .idx(pos)
            .unwrap_or_else(|| panic!("Candidate::set_open: {pos:?} is off the scratch grid"));
        self.open[i] = true;
    }

    /// Iterates over every open cell, row by row
    pub fn open_cells(&self) -> impl Iterator<Item = Pos> + '_ {
        Rect {
            x: 0,
            y: 0,
            width: self.width,
            height: self.height,
        }
        .positions()
        .filter(|&pos| self.is_open(pos))
    }

    /// Returns the door site facing `facing`, if the candidate has one
    ///
    /// * `facing` (`Direction`) - The outward direction to look for
    pub fn door_site(&self, facing: Direction) -> Option<DoorSite> {
        self.door_sites
            .iter()
            .copied()
            .find(|site| site.facing == facing)
    }
}

/// Designs a small/medium room or (with `LARGE_HALL_CHANCE_PERCENT`) a large hall, centred on a
/// scratch grid the size of the level, then chooses its door sites and maybe adds a hallway
///
/// * `width` (`i32`) - Scratch grid width (the level width)
/// * `height` (`i32`) - Scratch grid height (the level height)
/// * `wants_hallway` (`bool`) - If true, try to attach a hallway (the caller rolls
///   `HALLWAY_CHANCE_PERCENT`)
/// * `rng` (`&mut GameRng`) - Random number generator
///
/// # Panics
///
/// Panics if the scratch grid is smaller than the largest large hall; `generate` guarantees the
/// level is bigger than that.
pub fn design_candidate(
    width: i32,
    height: i32,
    wants_hallway: bool,
    rng: &mut GameRng,
) -> Candidate {
    let (width_range, height_range) = if rng.random_ratio(LARGE_HALL_CHANCE_PERCENT, 100) {
        (LARGE_HALL_WIDTH, LARGE_HALL_HEIGHT)
    } else {
        (ROOM_WIDTH, ROOM_HEIGHT)
    };
    let room_width = rng.random_range(width_range);
    let room_height = rng.random_range(height_range);

    let mut candidate = Candidate::new(width, height);
    candidate.room = Rect {
        x: (width - room_width) / 2,
        y: (height - room_height) / 2,
        width: room_width,
        height: room_height,
    };
    for pos in candidate.room.positions() {
        candidate.set_open(pos);
    }
    candidate.door_sites = choose_door_sites(&candidate, rng);
    if wants_hallway {
        attach_hallway(&mut candidate, rng);
    }
    candidate
}

/// Bolts a straight hallway onto one door site and replaces all door sites with the single
/// site just past the hallway's far end; leaves the candidate unchanged if no direction has room
///
/// Like Brogue's `attachHallwayTo`: the cardinals are shuffled and the first one with a door site
/// whose cell `max_len` steps out is still on the scratch grid wins, where `max_len` is the
/// longest hallway for that axis. Hallway cells start at the door site itself, so the hallway
/// touches the room directly. Brogue's chance of extra side exits at the far end is left out.
///
/// * `candidate` (`&mut Candidate`) - The candidate to extend
/// * `rng` (`&mut GameRng`) - Random number generator (direction and length)
fn attach_hallway(candidate: &mut Candidate, rng: &mut GameRng) {
    let mut dirs = Direction::CARDINALS;
    dirs.shuffle(rng);
    let chosen = dirs.into_iter().find_map(|dir| {
        let lengths = if matches!(dir, Direction::Up | Direction::Down) {
            VERTICAL_HALLWAY_LENGTH
        } else {
            HORIZONTAL_HALLWAY_LENGTH
        };
        let site = candidate.door_site(dir)?;
        candidate
            .in_bounds(site.pos.step(dir, *lengths.end()))
            .then_some((site, lengths))
    });
    let Some((site, lengths)) = chosen else {
        return;
    };

    let length = rng.random_range(lengths);
    let cells: Vec<Pos> = (0..length).map(|k| site.pos.step(site.facing, k)).collect();
    for &pos in &cells {
        candidate.set_open(pos);
    }
    candidate.hallway = cells;
    candidate.door_sites = vec![DoorSite {
        pos: site.pos.step(site.facing, length),
        facing: site.facing,
    }];
}

/// Picks at most one door site per cardinal direction: a closed cell with exactly one open
/// cardinal neighbour whose outward ray of `DOOR_SITE_RAY_LENGTH` cells stays clear of the candidate
///
/// Directions are walked in `Direction::CARDINALS` order and cells in row-major order, so the
/// result depends only on the RNG. Ray cells off the scratch grid count as clear, as in Brogue's
/// `chooseRandomDoorSites`.
///
/// * `candidate` (`&Candidate`) - The candidate whose open cells are already drawn
/// * `rng` (`&mut GameRng`) - Random number generator (chooses among valid sites per direction)
fn choose_door_sites(candidate: &Candidate, rng: &mut GameRng) -> Vec<DoorSite> {
    let grid = Rect {
        x: 0,
        y: 0,
        width: candidate.width,
        height: candidate.height,
    };
    let in_bounds = |pos: Pos| candidate.in_bounds(pos);
    let is_open = |pos: Pos| candidate.is_open(pos);

    let mut door_sites = Vec::new();
    for facing in Direction::CARDINALS {
        let valid: Vec<Pos> = grid
            .positions()
            .filter(|&pos| {
                single_open_side_facing(pos, in_bounds, is_open) == Some(facing)
                    && (1..=DOOR_SITE_RAY_LENGTH).all(|k| !is_open(pos.step(facing, k)))
            })
            .collect();
        if !valid.is_empty() {
            let pos = valid[rng.random_range(0..valid.len())];
            door_sites.push(DoorSite { pos, facing });
        }
    }
    door_sites
}

/// Returns the outward direction if `pos` is closed and has exactly one open cardinal neighbour
/// (the cell beyond it in that direction must also be in bounds); shared by door sites and
/// attachment points, like Brogue's `directionOfDoorSite`
///
/// `is_open` is only called on positions for which `in_bounds` returned true.
///
/// * `pos` (`Pos`) - The cell to test
/// * `in_bounds` (`impl Fn(Pos) -> bool`) - Whether a position is on the grid
/// * `is_open` (`impl Fn(Pos) -> bool`) - Whether a position is open
pub fn single_open_side_facing(
    pos: Pos,
    in_bounds: impl Fn(Pos) -> bool,
    is_open: impl Fn(Pos) -> bool,
) -> Option<Direction> {
    if !in_bounds(pos) || is_open(pos) {
        return None;
    }
    let mut facing = None;
    for dir in Direction::CARDINALS {
        let neighbour = pos.step(dir, 1);
        if !in_bounds(neighbour) || !is_open(neighbour) {
            continue;
        }
        if facing.is_some() {
            // A second open side: not a single-sided wall
            return None;
        }
        facing = Some(dir.opposite());
    }
    facing.filter(|&out| in_bounds(pos.step(out, 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds `in_bounds` / `is_open` closures over an ASCII grid (`.` open, anything else closed)
    ///
    /// * `rows` (`&'a [&str]`) - The grid, top row first; all rows the same length
    fn grid<'a>(rows: &'a [&str]) -> (impl Fn(Pos) -> bool + 'a, impl Fn(Pos) -> bool + 'a) {
        let width = rows.first().map_or(0, |r| r.len()) as i32;
        let height = rows.len() as i32;
        let in_bounds = move |p: Pos| p.x >= 0 && p.x < width && p.y >= 0 && p.y < height;
        let is_open = move |p: Pos| {
            assert!(in_bounds(p), "is_open called off the grid at {p:?}");
            rows[p.y as usize].as_bytes()[p.x as usize] == b'.'
        };
        (in_bounds, is_open)
    }

    /// A wall with one open neighbour faces away from it, in every cardinal direction
    #[test]
    fn one_open_side_faces_away_from_it() {
        let rows = ["#####", "#####", "##.##", "#####", "#####"];
        let (in_bounds, is_open) = grid(&rows);
        let cases = [
            (Pos::new(2, 1), Direction::Up),
            (Pos::new(2, 3), Direction::Down),
            (Pos::new(1, 2), Direction::Left),
            (Pos::new(3, 2), Direction::Right),
        ];
        for (pos, expected) in cases {
            assert_eq!(
                single_open_side_facing(pos, &in_bounds, &is_open),
                Some(expected),
                "{pos:?}"
            );
        }
    }

    #[test]
    fn two_open_sides_is_none() {
        // (2, 1) sits between two open cells: opposite sides
        let rows = ["#####", "#.#.#", "#####"];
        let (in_bounds, is_open) = grid(&rows);
        assert_eq!(
            single_open_side_facing(Pos::new(2, 1), &in_bounds, &is_open),
            None
        );
        // (2, 1) touches open cells to the left and below: adjacent sides
        let rows = ["####", "#.##", "##.#", "####"];
        let (in_bounds, is_open) = grid(&rows);
        assert_eq!(
            single_open_side_facing(Pos::new(2, 1), &in_bounds, &is_open),
            None
        );
    }

    #[test]
    fn open_cell_is_none() {
        let rows = ["###", "#..", "###"];
        let (in_bounds, is_open) = grid(&rows);
        assert_eq!(
            single_open_side_facing(Pos::new(1, 1), &in_bounds, &is_open),
            None
        );
    }

    #[test]
    fn facing_off_the_grid_is_none() {
        // (0, 1) and (1, 0) are border walls whose outward cell is off the grid
        let rows = ["###", "#.#", "###"];
        let (in_bounds, is_open) = grid(&rows);
        assert_eq!(
            single_open_side_facing(Pos::new(0, 1), &in_bounds, &is_open),
            None
        );
        assert_eq!(
            single_open_side_facing(Pos::new(1, 0), &in_bounds, &is_open),
            None
        );
        // One wall further in, the outward cell is on the grid
        let rows = ["#####", "#####", "##.##", "#####", "#####"];
        let (in_bounds, is_open) = grid(&rows);
        assert_eq!(
            single_open_side_facing(Pos::new(1, 2), &in_bounds, &is_open),
            Some(Direction::Left)
        );
    }

    #[test]
    fn new_candidate_has_no_open_cells() {
        let candidate = Candidate::new(8, 5);
        assert_eq!(candidate.open_cells().count(), 0);
        assert!(candidate.hallway.is_empty());
        assert!(candidate.door_sites.is_empty());
        for facing in Direction::CARDINALS {
            assert_eq!(candidate.door_site(facing), None, "{facing:?}");
        }
    }

    #[test]
    fn is_open_is_false_off_grid() {
        let mut candidate = Candidate::new(4, 3);
        candidate.open.fill(true);
        for pos in [
            Pos::new(-1, 0),
            Pos::new(0, -1),
            Pos::new(4, 0),
            Pos::new(0, 3),
            Pos::new(4, 3),
        ] {
            assert!(!candidate.in_bounds(pos), "{pos:?}");
            assert!(!candidate.is_open(pos), "{pos:?}");
        }
        assert!(candidate.is_open(Pos::new(3, 2)));
    }

    /// `open_cells` lists open cells row by row and `door_site` finds a site by facing
    #[test]
    fn open_cells_and_door_site_lookup() {
        let mut candidate = Candidate::new(4, 3);
        let cells = [Pos::new(2, 0), Pos::new(1, 1), Pos::new(3, 2)];
        for pos in cells {
            let i = candidate.idx(pos).unwrap();
            candidate.open[i] = true;
        }
        assert_eq!(candidate.open_cells().collect::<Vec<_>>(), cells);

        let site = DoorSite {
            pos: Pos::new(0, 1),
            facing: Direction::Left,
        };
        candidate.door_sites.push(site);
        assert_eq!(candidate.door_site(Direction::Left), Some(site));
        assert_eq!(candidate.door_site(Direction::Right), None);
    }

    /// Without a hallway, the room is centred, the only open area, and small/medium or large hall sized
    #[test]
    fn design_candidate_centres_one_open_room() {
        use rand::SeedableRng;

        let level = crate::level::Level::default_size();
        let (width, height) = (level.width, level.height);
        let (mut halls, mut small) = (0, 0);
        for seed in 0..100 {
            let candidate =
                design_candidate(width, height, false, &mut GameRng::seed_from_u64(seed));
            let room = candidate.room;
            assert_eq!((candidate.width, candidate.height), (width, height));

            // Centred: the gaps on either side differ by at most one cell
            let (left, right) = (room.x, width - 1 - room.right());
            let (top, bottom) = (room.y, height - 1 - room.bottom());
            assert!(
                right - left == 0 || right - left == 1,
                "seed {seed}: {room:?}"
            );
            assert!(
                bottom - top == 0 || bottom - top == 1,
                "seed {seed}: {room:?}"
            );

            assert!(
                candidate.open_cells().eq(room.positions()),
                "seed {seed}: open cells differ from {room:?}"
            );
            assert!(candidate.hallway.is_empty(), "seed {seed}");

            // A rectangle has a door site on each side, one step outside its edge
            let facings: Vec<_> = candidate.door_sites.iter().map(|s| s.facing).collect();
            assert_eq!(facings, Direction::CARDINALS, "seed {seed}");
            for site in &candidate.door_sites {
                let inside = site.pos.step(site.facing.opposite(), 1);
                assert!(
                    room.contains(inside),
                    "seed {seed}: {site:?} not on {room:?}"
                );
            }

            if LARGE_HALL_WIDTH.contains(&room.width) && LARGE_HALL_HEIGHT.contains(&room.height) {
                halls += 1;
            } else if ROOM_WIDTH.contains(&room.width) && ROOM_HEIGHT.contains(&room.height) {
                small += 1;
            } else {
                panic!("seed {seed}: {room:?} is in neither size range");
            }
        }
        assert!(halls > 0 && small > halls, "halls {halls}, small {small}");
    }

    /// On a default-size grid, `wants_hallway = false` never adds a hallway and `true` always does
    #[test]
    fn wants_hallway_switches_the_hallway() {
        use rand::SeedableRng;

        // Even the largest large hall (22x8) centred on 80x30 leaves room for a 15-cell horizontal
        // or 9-cell vertical hallway, so `true` must always find a direction
        let level = crate::level::Level::default_size();
        for seed in 0..100 {
            let without = design_candidate(
                level.width,
                level.height,
                false,
                &mut GameRng::seed_from_u64(seed),
            );
            assert!(
                without.hallway.is_empty() && without.open_cells().eq(without.room.positions()),
                "seed {seed}: hallway {:?} without wants_hallway",
                without.hallway
            );

            let with = design_candidate(
                level.width,
                level.height,
                true,
                &mut GameRng::seed_from_u64(seed),
            );
            assert!(
                !with.hallway.is_empty(),
                "seed {seed}: no hallway for {:?} with wants_hallway",
                with.room
            );
        }
    }

    /// A site whose outward ray re-enters the candidate within `DOOR_SITE_RAY_LENGTH` is skipped
    #[test]
    fn door_site_ray_must_clear_the_candidate() {
        use rand::SeedableRng;

        // Two open cells in one column, 6 apart: the Down site of the upper one and the Up site of
        // the lower one each see the other cell along their rays
        let mut candidate = Candidate::new(7, 15);
        candidate.set_open(Pos::new(3, 2));
        candidate.set_open(Pos::new(3, 8));
        for seed in 0..20 {
            let sites = choose_door_sites(&candidate, &mut GameRng::seed_from_u64(seed));
            let up = DoorSite {
                pos: Pos::new(3, 1),
                facing: Direction::Up,
            };
            let down = DoorSite {
                pos: Pos::new(3, 9),
                facing: Direction::Down,
            };
            assert_eq!(&sites[..2], &[up, down], "seed {seed}");
            assert_eq!(sites.len(), 4, "seed {seed}");
        }
    }
}
