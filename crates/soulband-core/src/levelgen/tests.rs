//! Tests for the level generator: shared helpers, and the property and statistical tests.
//!
//! The rules these tests check are listed in the `levelgen` module docs (`mod.rs`), each with the
//! name of the test that checks it.

use std::collections::HashSet;

use crate::rng::GameRng;
use proptest::prelude::{any, prop_assert, prop_assert_eq, proptest, ProptestConfig};
use rand::SeedableRng;

use super::accretion::cells_fit_at;
use super::rooms::{design_candidate, Candidate, DoorSite};
use super::*;
use crate::direction::Direction;
use crate::level::{GeometricShape, RoomShape, RoomTheme, TileType};

/// Generates a default-size level from `seed` and returns it with the generation report
///
/// * `seed` (`u64`) - Seed for the `GameRng` passed to `generate`
fn generate_level(seed: u64) -> (Level, GenerationReport) {
    let mut level = Level::default_size();
    let mut rng = GameRng::seed_from_u64(seed);
    let report = generate(&mut level, &mut rng);
    (level, report)
}

/// Formats the seed and the level's ASCII map, for property-test failure messages
///
/// * `seed` (`u64`) - The seed the level was generated from
/// * `level` (`&Level`) - The generated level
fn describe(seed: u64, level: &Level) -> String {
    format!("seed: {seed}\n{}", level.to_ascii())
}

/// Checks that the level's open tiles are connected (cardinal steps only)
///
/// Flood-fills from the first open tile in row order. A level with no open tiles counts as
/// connected. Returns the result instead of panicking so property tests can `prop_assert_eq!` it
/// against `Ok(())` and print the map with `describe`.
///
/// * `level` (`&Level`) - The level to check
///
/// # Errors
///
/// Returns the open tiles the flood fill did not reach, in row order.
fn assert_connected(level: &Level) -> Result<(), Vec<Pos>> {
    let Some(start) = level.positions().find(|&pos| level.is_passable(pos)) else {
        return Ok(());
    };

    let mut reached = vec![false; level.tiles.len()];
    let mut stack = vec![start];
    while let Some(pos) = stack.pop() {
        let Some(i) = level.idx(pos) else {
            continue;
        };
        if reached[i] || !level.is_passable(pos) {
            continue;
        }
        reached[i] = true;
        stack.extend(Direction::CARDINALS.into_iter().map(|dir| pos.step(dir, 1)));
    }

    let unreached: Vec<Pos> = level
        .positions()
        .filter(|&pos| level.is_passable(pos) && level.idx(pos).is_some_and(|i| !reached[i]))
        .collect();
    if unreached.is_empty() {
        Ok(())
    } else {
        Err(unreached)
    }
}

/// Formats the seed, the candidate's room, hallway and door sites, and an ASCII render of its
/// scratch grid (`.` open, `#` closed, `^` `v` `<` `>` door sites by facing), for property-test
/// failure messages
///
/// * `seed` (`u64`) - The seed the candidate was designed from
/// * `candidate` (`&Candidate`) - The designed candidate
fn describe_candidate(seed: u64, candidate: &Candidate) -> String {
    let mut out = format!(
        "seed: {seed}\nroom: {:?}\nhallway: {:?}\ndoor sites: {:?}\n",
        candidate.room, candidate.hallway, candidate.door_sites
    );
    for y in 0..candidate.height {
        for x in 0..candidate.width {
            let pos = Pos::new(x, y);
            let glyph = match candidate.door_sites.iter().find(|site| site.pos == pos) {
                Some(site) => match site.facing {
                    Direction::Up => '^',
                    Direction::Down => 'v',
                    Direction::Left => '<',
                    Direction::Right => '>',
                    _ => '?',
                },
                None if candidate.is_open(pos) => '.',
                None => '#',
            };
            out.push(glyph);
        }
        out.push('\n');
    }
    out
}

/// Generating twice from the same seed gives the same tiles, rooms and report
#[test]
fn same_seed_same_level() {
    for seed in [0, 1, u64::MAX] {
        let (a, report_a) = generate_level(seed);
        let (b, report_b) = generate_level(seed);
        assert!(
            a.tiles == b.tiles && a.rooms == b.rooms && report_a == report_b,
            "{}\n{}",
            describe(seed, &a),
            describe(seed, &b)
        );
    }
}

/// The smallest level that holds the largest large hall plus a wall margin generates fine
#[test]
fn smallest_level_generates() {
    let width = *LARGE_HALL_WIDTH.end() + 2;
    let height = *LARGE_HALL_HEIGHT.end() + 2;
    let mut level = Level::new(width, height);
    generate(&mut level, &mut GameRng::seed_from_u64(0));
    assert_eq!(level.tiles.len(), (width * height) as usize);
}

/// On the smallest level, candidates that fit nowhere are discarded but still use up attempts
#[test]
fn smallest_level_uses_every_attempt() {
    let width = *LARGE_HALL_WIDTH.end() + 2;
    let height = *LARGE_HALL_HEIGHT.end() + 2;
    // A few small rooms can squeeze in beside a short or narrow first room, but for many seeds
    // the first room leaves no space and every candidate is discarded
    let mut only_first_room = 0;
    for seed in 0..20 {
        let mut level = Level::new(width, height);
        let report = generate(&mut level, &mut GameRng::seed_from_u64(seed));

        // `MAX_ROOMS` is not below `MAX_PLACEMENT_ATTEMPTS`, so only the attempt limit can stop
        // the loop here; on a seed with no attached rooms, every counted attempt was discarded
        assert_eq!(
            report.placement_attempts,
            MAX_PLACEMENT_ATTEMPTS,
            "{}",
            describe(seed, &level)
        );
        // Each attached room adds one doorway; a discarded candidate leaves nothing behind. Loop
        // openings are doorways too, so replay just the accretion steps from the same seed (as
        // `generate` runs them first) and count the doorways they record
        let mut accreted = Level::new(width, height);
        let mut rng = GameRng::seed_from_u64(seed);
        let mut accretion_report = GenerationReport::default();
        accretion::carve_first_room(&mut accreted, &mut rng);
        accretion::attach_rooms(&mut accreted, &mut accretion_report, &mut rng);
        assert_eq!(accreted.rooms, level.rooms, "{}", describe(seed, &level));
        assert_eq!(
            accretion_report.doorways.len(),
            level.rooms.len() - 1,
            "{}",
            describe(seed, &level)
        );
        if level.rooms.len() == 1 {
            only_first_room += 1;
        }
    }
    assert!(
        only_first_room > 0,
        "every seed attached a room, so no seed had no space for extra rooms"
    );
}

/// A level one tile too narrow for the largest large hall plus margin panics
#[test]
#[should_panic(expected = "level width")]
fn too_narrow_level_panics() {
    let mut level = Level::new(*LARGE_HALL_WIDTH.end() + 1, Level::DEFAULT_HEIGHT);
    generate(&mut level, &mut GameRng::seed_from_u64(0));
}

/// A level one tile too short for the largest large hall plus margin panics
#[test]
#[should_panic(expected = "level height")]
fn too_short_level_panics() {
    let mut level = Level::new(Level::DEFAULT_WIDTH, *LARGE_HALL_HEIGHT.end() + 1);
    generate(&mut level, &mut GameRng::seed_from_u64(0));
}

/// Room counts by kind over a set of generated levels
#[derive(Debug, Default)]
struct RoomMix {
    /// Rooms inside the small/medium size ranges
    small_medium: usize,
    /// Large halls at `rooms[0]`
    first_large_halls: usize,
    /// Large halls at any later index
    later_large_halls: usize,
    /// Rooms in neither size range (`room_sizes_and_margins` says there are none)
    unclassified: usize,
}

impl RoomMix {
    /// Total number of rooms counted
    fn total(&self) -> usize {
        self.small_medium + self.first_large_halls + self.later_large_halls + self.unclassified
    }
}

/// Generates default-size levels from seeds `0..100` and counts their rooms by size range
///
/// A room is small/medium if its width and height are in `ROOM_WIDTH` and `ROOM_HEIGHT`, and a
/// large hall if they are in `LARGE_HALL_WIDTH` and `LARGE_HALL_HEIGHT`, as
/// `room_sizes_and_margins` and `first_room_is_centred_large_hall` check. Prints the counts so
/// `cargo test -- --nocapture` shows the room mix.
fn room_mix_over_100_seeds() -> RoomMix {
    let mut mix = RoomMix::default();
    for seed in 0..100 {
        let (level, _report) = generate_level(seed);
        for (index, room) in level.rooms.iter().enumerate() {
            let rect = room.bounding_box;
            if ROOM_WIDTH.contains(&rect.width) && ROOM_HEIGHT.contains(&rect.height) {
                mix.small_medium += 1;
            } else if LARGE_HALL_WIDTH.contains(&rect.width)
                && LARGE_HALL_HEIGHT.contains(&rect.height)
            {
                if index == 0 {
                    mix.first_large_halls += 1;
                } else {
                    mix.later_large_halls += 1;
                }
            } else {
                mix.unclassified += 1;
            }
        }
    }
    println!("room mix over seeds 0..100: {mix:?}, total {}", mix.total());
    mix
}

/// Over seeds `0..100`, at least one large hall appears somewhere other than `rooms[0]`
#[test]
fn some_large_hall_besides_first_room() {
    let mix = room_mix_over_100_seeds();
    assert!(
        mix.later_large_halls >= 1,
        "no large hall after rooms[0] over seeds 0..100: {mix:?}, total {}",
        mix.total()
    );
}

/// Over seeds `0..100`, small/medium rooms are more than half of all rooms
#[test]
fn small_medium_rooms_are_majority() {
    let mix = room_mix_over_100_seeds();
    assert!(
        mix.small_medium * 2 > mix.total(),
        "small/medium rooms are not a majority over seeds 0..100: {mix:?}, total {}",
        mix.total()
    );
}

/// `assert_connected` follows floors and doors cardinally, and diagonal contact does not connect
#[test]
fn assert_connected_uses_cardinal_steps() {
    let connected = Level::from_ascii(&["#####", "#.+.#", "###.#", "#####"]);
    assert_eq!(assert_connected(&connected), Ok(()));

    let no_open_tiles = Level::from_ascii(&["###", "###"]);
    assert_eq!(assert_connected(&no_open_tiles), Ok(()));

    let diagonal_only = Level::from_ascii(&["####", "#.##", "##.#", "####"]);
    assert_eq!(assert_connected(&diagonal_only), Err(vec![Pos::new(2, 2)]));
}

/// `finish_doorways` makes each doorway a door or floor with no room id and touches nothing else
#[test]
fn finish_doorways_only_changes_doorways() {
    let rows = ["#######", "#.....#", "#######"];
    let fixture = Level::from_ascii(&rows);
    let doorways: Vec<Pos> = (1..=5).map(|x| Pos::new(x, 1)).collect();
    let (mut doors, mut floors) = (0, 0);
    for seed in 0..20 {
        let mut level = Level::from_ascii(&rows);
        finish_doorways(&mut level, &doorways, &mut GameRng::seed_from_u64(seed));
        for pos in level.positions() {
            let tile = level.get(pos).expect("position is on the map");
            if doorways.contains(&pos) {
                assert_eq!(tile.room_id, None, "seed {seed}, doorway {pos:?}");
                match tile.tile_type {
                    TileType::Door => doors += 1,
                    TileType::Floor => floors += 1,
                    TileType::Wall => panic!("seed {seed}: doorway {pos:?} became a wall"),
                }
            } else {
                assert_eq!(Some(tile), fixture.get(pos), "seed {seed}, tile {pos:?}");
            }
        }
    }
    assert!(doors > 0 && floors > 0, "doors {doors}, floors {floors}");
}

/// Over seeds `0..100`, door tiles are between 50% and 70% of all doorways
#[test]
fn door_ratio_over_100_seeds() {
    let (mut doors, mut doorways) = (0usize, 0usize);
    for seed in 0..100 {
        let (level, report) = generate_level(seed);
        doorways += report.doorways.len();
        doors += report
            .doorways
            .iter()
            .filter(|&&pos| level.get(pos).map(|tile| tile.tile_type) == Some(TileType::Door))
            .count();
    }
    assert!(doorways > 0, "no doorways over seeds 0..100");
    let ratio = doors as f64 / doorways as f64;
    println!(
        "door ratio over seeds 0..100: {doors}/{doorways} = {:.1}%",
        ratio * 100.0
    );
    assert!(
        (0.5..=0.7).contains(&ratio),
        "door ratio {doors}/{doorways} = {:.1}% is outside 50%..=70%",
        ratio * 100.0
    );
}

// Property tests. Each one runs 100 cases; proptest picks a random `u64` seed per case and, on
// failure, shrinks it and reports the smallest failing seed. Every assertion message includes
// `describe(seed, &level)` (or `describe_candidate` for candidate tests) so the failing map is
// printed too.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// A generated level has width x height tiles and every map border tile is a wall
    #[test]
    fn grid_shape_and_solid_border(seed in any::<u64>()) {
        let (level, _report) = generate_level(seed);

        prop_assert_eq!(
            level.tiles.len(),
            (level.width * level.height) as usize,
            "{}",
            describe(seed, &level)
        );

        for pos in level.positions().filter(|&pos| level.is_border(pos)) {
            let tile_type = level.get(pos).map(|tile| tile.tile_type);
            prop_assert_eq!(
                tile_type,
                Some(TileType::Wall),
                "border tile {:?} is not a wall\n{}",
                pos,
                describe(seed, &level)
            );
        }
    }

    /// Every room is small/medium or large hall sized and has a wall between it and the border
    #[test]
    fn room_sizes_and_margins(seed in any::<u64>()) {
        let (level, _report) = generate_level(seed);

        for room in &level.rooms {
            let rect = room.bounding_box;

            let small_or_medium =
                ROOM_WIDTH.contains(&rect.width) && ROOM_HEIGHT.contains(&rect.height);
            let large_hall =
                LARGE_HALL_WIDTH.contains(&rect.width) && LARGE_HALL_HEIGHT.contains(&rect.height);
            prop_assert!(
                small_or_medium || large_hall,
                "room {} {:?} is neither small/medium nor large hall sized\n{}",
                room.id,
                rect,
                describe(seed, &level)
            );

            // Inside 1..width-1 x 1..height-1: columns 0 and width-1, rows 0 and height-1 stay wall
            prop_assert!(
                rect.x >= 1
                    && rect.y >= 1
                    && rect.right() <= level.width - 2
                    && rect.bottom() <= level.height - 2,
                "room {} {:?} touches the map border\n{}",
                room.id,
                rect,
                describe(seed, &level)
            );
        }
    }

    /// `rooms[0]` is a large hall centred within `FIRST_ROOM_MAX_CENTER_OFFSET` of the level centre
    #[test]
    fn first_room_is_centred_large_hall(seed in any::<u64>()) {
        let (level, _report) = generate_level(seed);

        prop_assert!(!level.rooms.is_empty(), "no rooms\n{}", describe(seed, &level));
        let rect = level.rooms[0].bounding_box;

        prop_assert!(
            LARGE_HALL_WIDTH.contains(&rect.width) && LARGE_HALL_HEIGHT.contains(&rect.height),
            "first room {:?} is not a large hall\n{}",
            rect,
            describe(seed, &level)
        );

        let center = rect.center();
        let dx = (center.x - level.width / 2).abs();
        let dy = (center.y - level.height / 2).abs();
        prop_assert!(
            dx <= FIRST_ROOM_MAX_CENTER_OFFSET && dy <= FIRST_ROOM_MAX_CENTER_OFFSET,
            "first room {:?} centre {:?} is ({}, {}) from the level centre\n{}",
            rect,
            center,
            dx,
            dy,
            describe(seed, &level)
        );
    }

    /// Door sites are closed, face distinct ways, have one open neighbour behind, and a clear ray
    #[test]
    fn door_sites_are_valid(seed in any::<u64>(), wants_hallway in any::<bool>()) {
        let level = Level::default_size();
        let candidate = design_candidate(
            level.width,
            level.height,
            wants_hallway,
            &mut GameRng::seed_from_u64(seed),
        );
        let sites = &candidate.door_sites;

        prop_assert!(
            sites.len() <= 4,
            "{} door sites\n{}",
            sites.len(),
            describe_candidate(seed, &candidate)
        );
        for (i, a) in sites.iter().enumerate() {
            prop_assert!(
                sites[i + 1..].iter().all(|b| b.facing != a.facing),
                "two door sites face {:?}\n{}",
                a.facing,
                describe_candidate(seed, &candidate)
            );
        }

        for site in sites {
            prop_assert!(
                candidate.in_bounds(site.pos) && !candidate.is_open(site.pos),
                "{:?} is not a closed scratch cell\n{}",
                site,
                describe_candidate(seed, &candidate)
            );

            let open_neighbours: Vec<Direction> = Direction::CARDINALS
                .into_iter()
                .filter(|&dir| candidate.is_open(site.pos.step(dir, 1)))
                .collect();
            prop_assert_eq!(
                open_neighbours,
                vec![site.facing.opposite()],
                "{:?} does not have exactly one open neighbour, behind its facing\n{}",
                site,
                describe_candidate(seed, &candidate)
            );

            // `is_open` is false off the grid, so ray cells past the edge count as closed
            for k in 1..=DOOR_SITE_RAY_LENGTH {
                let ray_cell = site.pos.step(site.facing, k);
                prop_assert!(
                    !candidate.is_open(ray_cell),
                    "{:?}: ray cell {:?} ({} out) is open\n{}",
                    site,
                    ray_cell,
                    k,
                    describe_candidate(seed, &candidate)
                );
            }
        }
    }

    /// A hallway is a straight in-range line off the room's edge, ending in its only door site
    #[test]
    fn hallway_geometry(seed in any::<u64>()) {
        let level = Level::default_size();
        let candidate = design_candidate(
            level.width,
            level.height,
            true,
            &mut GameRng::seed_from_u64(seed),
        );
        let (room, hallway) = (candidate.room, &candidate.hallway);
        let (Some(&first), Some(&last)) = (hallway.first(), hallway.last()) else {
            // No direction had room for a hallway; the property says nothing about this case
            return Ok(());
        };

        // The first cell is outside the room with exactly one cardinal neighbour inside it,
        // which fixes the hallway's direction
        let into_room: Vec<Direction> = Direction::CARDINALS
            .into_iter()
            .filter(|&dir| room.contains(first.step(dir, 1)))
            .collect();
        prop_assert!(
            !room.contains(first) && into_room.len() == 1,
            "first hallway cell {:?} is not just outside one edge of the room\n{}",
            first,
            describe_candidate(seed, &candidate)
        );
        let dir = into_room[0].opposite();

        // Straight and 1-wide: cell k is k steps from the first, and nothing else besides the
        // room is open
        for (k, &cell) in hallway.iter().enumerate() {
            prop_assert_eq!(
                cell,
                first.step(dir, k as i32),
                "hallway cell {} is not in line going {:?}\n{}",
                k,
                dir,
                describe_candidate(seed, &candidate)
            );
        }
        let stray: Vec<Pos> = candidate
            .open_cells()
            .filter(|&pos| !room.contains(pos) && !hallway.contains(&pos))
            .collect();
        prop_assert!(
            stray.is_empty() && hallway.iter().all(|&cell| candidate.is_open(cell)),
            "open cells are not exactly the room plus the hallway (stray: {:?})\n{}",
            stray,
            describe_candidate(seed, &candidate)
        );

        let lengths = if matches!(dir, Direction::Up | Direction::Down) {
            VERTICAL_HALLWAY_LENGTH
        } else {
            HORIZONTAL_HALLWAY_LENGTH
        };
        prop_assert!(
            lengths.contains(&(hallway.len() as i32)),
            "{:?} hallway length {} is outside {:?}\n{}",
            dir,
            hallway.len(),
            lengths,
            describe_candidate(seed, &candidate)
        );

        let expected_site = DoorSite { pos: last.step(dir, 1), facing: dir };
        prop_assert_eq!(
            &candidate.door_sites,
            &vec![expected_site],
            "door sites are not just the one past the hallway's far end\n{}",
            describe_candidate(seed, &candidate)
        );

        let open_neighbours: Vec<Pos> = Direction::ALL
            .into_iter()
            .map(|d| expected_site.pos.step(d, 1))
            .filter(|&pos| candidate.is_open(pos))
            .collect();
        prop_assert_eq!(
            open_neighbours,
            vec![last],
            "door site {:?} has open neighbours other than the hallway's last cell\n{}",
            expected_site,
            describe_candidate(seed, &candidate)
        );
    }

    /// `cells_fit_at` agrees with a naive 3x3 check for any level, candidate and offset
    #[test]
    fn fit_check_matches_the_rule(
        level_seed in any::<u64>(),
        candidate_seed in any::<u64>(),
        wants_hallway in any::<bool>(),
        // The candidate is centred on a level-sized scratch grid, so small offsets overlap the
        // first room, mid-range ones land in solid wall, and large ones push cells off the map
        dx in -40..=40i32,
        dy in -15..=15i32,
    ) {
        let (level, _report) = generate_level(level_seed);
        let candidate = design_candidate(
            level.width,
            level.height,
            wants_hallway,
            &mut GameRng::seed_from_u64(candidate_seed),
        );
        let offset = Pos::new(dx, dy);

        // Naive rule: scan the whole scratch grid, and for each open cell check the 3x3 block
        // around its shifted position by hand against the raw tile vector
        let mut expected = true;
        for y in 0..candidate.height {
            for x in 0..candidate.width {
                if !candidate.is_open(Pos::new(x, y)) {
                    continue;
                }
                for ny in y + dy - 1..=y + dy + 1 {
                    for nx in x + dx - 1..=x + dx + 1 {
                        let on_map = nx >= 0 && nx < level.width && ny >= 0 && ny < level.height;
                        if !on_map
                            || level.tiles[(ny * level.width + nx) as usize]
                                .tile_type
                                .is_passable()
                        {
                            expected = false;
                        }
                    }
                }
            }
        }

        prop_assert_eq!(
            cells_fit_at(&level, candidate.open_cells(), offset),
            expected,
            "offset {:?}\n{}\n{}",
            offset,
            describe(level_seed, &level),
            describe_candidate(candidate_seed, &candidate)
        );
    }

    /// Room/attempt counts are capped, rooms are indexed Normal rectangles, tile room ids match
    #[test]
    fn room_bookkeeping(seed in any::<u64>()) {
        let (level, report) = generate_level(seed);

        // `MAX_ROOMS` counts rooms attached after the first
        prop_assert!(
            level.rooms.len() <= MAX_ROOMS + 1,
            "{} rooms (max {})\n{}",
            level.rooms.len(),
            MAX_ROOMS + 1,
            describe(seed, &level)
        );
        prop_assert!(
            report.placement_attempts <= MAX_PLACEMENT_ATTEMPTS,
            "{} placement attempts (max {})\n{}",
            report.placement_attempts,
            MAX_PLACEMENT_ATTEMPTS,
            describe(seed, &level)
        );

        for (index, room) in level.rooms.iter().enumerate() {
            prop_assert_eq!(room.id, index, "room id is not its index\n{}", describe(seed, &level));
            prop_assert_eq!(
                &room.shape,
                &RoomShape::Geometric(GeometricShape::Rectangle),
                "room {} has the wrong shape\n{}",
                room.id,
                describe(seed, &level)
            );
            prop_assert_eq!(
                &room.theme,
                &RoomTheme::Normal,
                "room {} has the wrong theme\n{}",
                room.id,
                describe(seed, &level)
            );

            for pos in room.bounding_box.positions() {
                let tile = level.get(pos);
                prop_assert!(
                    tile.is_some_and(|tile| {
                        tile.tile_type == TileType::Floor && tile.room_id == Some(room.id)
                    }),
                    "tile {:?} inside room {} {:?} is {:?}\n{}",
                    pos,
                    room.id,
                    room.bounding_box,
                    tile,
                    describe(seed, &level)
                );
            }
        }

        // The converse: no tile claims a room it is not inside (or a room that does not exist)
        for pos in level.positions() {
            let Some(id) = level.get(pos).and_then(|tile| tile.room_id) else {
                continue;
            };
            prop_assert!(
                level.rooms.get(id).is_some_and(|room| room.bounding_box.contains(pos)),
                "tile {:?} has room id {} but is not inside that room's bounding box\n{}",
                pos,
                id,
                describe(seed, &level)
            );
        }
    }

    /// A cardinal flood fill from one open tile reaches every open tile of the level
    #[test]
    fn open_tiles_are_connected(seed in any::<u64>()) {
        let (level, _report) = generate_level(seed);

        prop_assert_eq!(
            assert_connected(&level),
            Ok(()),
            "open tiles not reached from the first open tile\n{}",
            describe(seed, &level)
        );
    }

    /// No two rooms overlap or touch, even diagonally (bounding box grown by 1 misses the other)
    #[test]
    fn rooms_are_separated(seed in any::<u64>()) {
        let (level, _report) = generate_level(seed);

        // Loops only turn walls into room-less floor, so room bounding boxes stay fixed and
        // the check holds on the final level too
        for (i, a) in level.rooms.iter().enumerate() {
            for b in &level.rooms[i + 1..] {
                let (ra, rb) = (a.bounding_box, b.bounding_box);
                let touching = ra.x - 1 <= rb.right()
                    && rb.x <= ra.right() + 1
                    && ra.y - 1 <= rb.bottom()
                    && rb.y <= ra.bottom() + 1;
                prop_assert!(
                    !touching,
                    "room {} {:?} overlaps or touches room {} {:?}\n{}",
                    a.id,
                    ra,
                    b.id,
                    rb,
                    describe(seed, &level)
                );
            }
        }
    }

    /// Open tiles are exactly one of room/hallway/doorway, with room ids and door types to match
    #[test]
    fn every_open_tile_is_accounted_for(seed in any::<u64>()) {
        let (level, report) = generate_level(seed);
        let hallway_tiles: HashSet<Pos> = report.hallway_tiles.iter().copied().collect();
        let doorways: HashSet<Pos> = report.doorways.iter().copied().collect();

        for pos in level.positions() {
            let Some(tile) = level.get(pos) else {
                continue;
            };

            // A room tile carries a room id and lies inside that room's bounding box
            let in_room = tile.room_id.is_some_and(|id| {
                level.rooms.get(id).is_some_and(|room| room.bounding_box.contains(pos))
            });
            let in_hallway = hallway_tiles.contains(&pos);
            let is_doorway = doorways.contains(&pos);

            if level.is_passable(pos) {
                let kinds = [in_room, in_hallway, is_doorway].into_iter().filter(|&k| k).count();
                prop_assert_eq!(
                    kinds,
                    1,
                    "open tile {:?} is {:?} with room {}, hallway {}, doorway {}\n{}",
                    pos,
                    tile,
                    in_room,
                    in_hallway,
                    is_doorway,
                    describe(seed, &level)
                );
            }

            if in_hallway || is_doorway {
                prop_assert_eq!(
                    tile.room_id,
                    None,
                    "hallway/doorway tile {:?} has a room id\n{}",
                    pos,
                    describe(seed, &level)
                );
            }
            if is_doorway {
                prop_assert!(
                    matches!(tile.tile_type, TileType::Door | TileType::Floor),
                    "doorway {:?} is {:?}\n{}",
                    pos,
                    tile.tile_type,
                    describe(seed, &level)
                );
            }
            if tile.tile_type == TileType::Door {
                prop_assert!(
                    is_doorway,
                    "door {:?} is not a doorway\n{}",
                    pos,
                    describe(seed, &level)
                );
            }
        }
    }

    /// No non-border wall has opposite open tile sides more than `LOOP_MIN_DISTANCE` steps apart
    #[test]
    fn loop_rule_holds_on_final_level(seed in any::<u64>()) {
        let (level, _report) = generate_level(seed);

        let pairs = [
            (Direction::Left, Direction::Right),
            (Direction::Up, Direction::Down),
        ];
        let walls = level.positions().filter(|&pos| {
            !level.is_border(pos)
                && level.get(pos).map(|tile| tile.tile_type) == Some(TileType::Wall)
        });
        for wall in walls {
            for (a, b) in pairs {
                let (side_a, side_b) = (wall.step(a, 1), wall.step(b, 1));
                if !(level.is_passable(side_a) && level.is_passable(side_b)) {
                    continue;
                }
                // Both sides are open, so `None` means no path at all, which `add_loops` treats
                // as far apart; it fails here too. No limit, so a failure reports the real distance.
                let distance = loops::walking_distance(&level, side_a, side_b, u32::MAX);
                prop_assert!(
                    distance.is_some_and(|d| d <= LOOP_MIN_DISTANCE),
                    "wall {:?} has open {:?}/{:?} sides {:?} and {:?} at walking distance {:?} \
                     (max {})\n{}",
                    wall,
                    a,
                    b,
                    side_a,
                    side_b,
                    distance,
                    LOOP_MIN_DISTANCE,
                    describe(seed, &level)
                );
            }
        }
    }

    /// Regenerating a used level from `seed_b` matches a fresh level generated from `seed_b`
    #[test]
    fn regeneration_replaces_everything(seed_a in any::<u64>(), seed_b in any::<u64>()) {
        let (mut reused, _report_a) = generate_level(seed_a);
        let report_reused = generate(&mut reused, &mut GameRng::seed_from_u64(seed_b));
        let (fresh, report_fresh) = generate_level(seed_b);

        prop_assert!(
            reused.tiles == fresh.tiles,
            "tiles differ: level first generated from seed {}, then regenerated\n{}\nfresh\n{}",
            seed_a,
            describe(seed_b, &reused),
            describe(seed_b, &fresh)
        );
        prop_assert!(
            reused.rooms == fresh.rooms,
            "rooms differ: level first generated from seed {}, then regenerated\n{}\nfresh\n{}",
            seed_a,
            describe(seed_b, &reused),
            describe(seed_b, &fresh)
        );
        prop_assert!(
            report_reused == report_fresh,
            "reports differ: level first generated from seed {}, then regenerated\n{:?}\nfresh\n{:?}\n{}",
            seed_a,
            report_reused,
            report_fresh,
            describe(seed_b, &fresh)
        );
    }
}

/// Seed 42's level, as generated when this test was written (`#` wall, `.` floor, `+` door)
const SEED_42_LEVEL: &str = "\
    ################################################################################\n\
    ###########################........#####################.....................###\n\
    ###################......##........#############.......#.....................###\n\
    ##...##############......##........##..................+.....................###\n\
    ##...#........#####......##........##..........#.......#.....................###\n\
    ##...#........#####......##........##..........#.......#.....................###\n\
    ##............#####......###+########..........#.......#######+#################\n\
    ##...#........########+###..........#..........###########.......###############\n\
    ######...................+..........+..........###########...........###########\n\
    ######........#####+######..........######################.......#...###########\n\
    ######........####....####..........#######################+######...###########\n\
    ######.###########....######.##+#################.....#.....######...###########\n\
    ####......########....##.....#................###.....#.....########.#.........#\n\
    ####......########....##.....#................###...........##....##.#.........#\n\
    ####.............+....##.....#................###.....#.....##....##.#.........#\n\
    #########+########....########................###.....#.....##....##.#.........#\n\
    ####..........#####.##########................###.....#.....##....##.+.........#\n\
    ####.........................+................###.....########....##.####+######\n\
    ####..........##########+###########.#+###########.###########....##.####.######\n\
    ####..........#######..........#####.#....########.###########....##.####.######\n\
    ####+#####.##########..........#####.#....########.###########.#####.####.######\n\
    #.......##...#.....##..........#####.#....#..........#....#..........####.######\n\
    #.......##.........##..........#####.#....................#..........####.######\n\
    #.......##...#.....##..........#.....#....#..........#....#..........###.....###\n\
    #.......######.....##................#....#..........#....#..........###.....###\n\
    #.......######.....####+########.....######..........#....#..........###.....###\n\
    ##############...........#######.....######..........#....+..........###.....###\n\
    ####################.....#######.....######..........#....######################\n\
    ####################.....#######################################################\n\
    ################################################################################\n\
";

/// Seed 42 always gives the same level. This fails if the generator changes how it uses the RNG,
/// since every seed then gives a different level. Update the map only when that is intended.
#[test]
fn seed_42_level_is_pinned() {
    let (level, _report) = generate_level(42);
    assert_eq!(
        level.to_ascii(),
        SEED_42_LEVEL,
        "now:\n{}",
        level.to_ascii()
    );
}
