//! The running game: the current level, the entities on it (the player, monsters and items),
//! and the random number generator.
//!
//! Entities live in a `hecs::World` (see `components.rs` and "ECS (hecs)" in
//! `docs/learning.md`). The player is one of them; `player` remembers which.
//!
//! # Rules
//!
//! - `same_seed_same_game`                      The same seed always gives the same level and the
//!                                              same player start.
//! - `player_starts_on_floor`                   After `new_game` and after `regenerate`, the player
//!                                              stands on a floor tile (never a door).
//! - `movement_respects_walls_and_edge`         A move succeeds exactly when the target tile is on
//!                                              the map, open (floor or door) and not covered by a
//!                                              monster; otherwise the player stays where they are.
//! - `test_apply_move_blocked_by_monster`       A large monster blocks moves onto every tile of its
//!                                              footprint, not just its top-left one.
//! - `exactly_one_player`                       The world always holds exactly one player entity,
//!                                              and it is the one `player` names.
//! - `entity_at_covers_footprints`              `entity_at` finds whatever covers a tile, on every
//!                                              tile of a large monster's footprint.
//! - `place_rejects_walls_occupied_and_player`  The wizard can place a monster only where every
//!                                              tile of its footprint is on the map, open (floor or
//!                                              door), and not covered by another entity (the
//!                                              player included).
//! - `wizard_places_any_unique`                 Apart from room, wizard placement has no limits:
//!                                              any species, including several copies of a unique,
//!                                              or a unique that has died. (Level population is
//!                                              stricter; see `populate.rs`.)
//! - `killing_removes_carried_items`            Killing a monster removes it and every item it
//!                                              wields, wears or carries, and records the kill at
//!                                              the current depth.
//! - `new_levels_have_monsters`                 New games and regenerated levels are filled with
//!                                              monsters (`populate.rs`). The player is placed
//!                                              first, so where they start doesn't depend on the
//!                                              monsters.
//! - `repopulate_clamps_depth`                  Repopulating clamps the depth to 1 to `MAX_DEPTH`.
//! - `report_matches_level`                     `report` describes the current level: the player
//!                                              started at `report.player_start`, and every monster
//!                                              in the population report is in the world, at its
//!                                              position, with its species.

use crate::action::Action;
use crate::components::{Footprint, Monster, Position};
use crate::data::{Bestiary, SpeciesId};
use crate::depth::MAX_DEPTH;
use crate::kills::{KillLog, Killer};
use crate::level;
use crate::levelgen::GenerationReport;
use crate::player;
use crate::populate::{self, PopulationReport};
use crate::pos::Pos;
use crate::rng::GameRng;
use crate::spawn;
use rand::SeedableRng;

/// Why a monster couldn't be placed
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaceError {
    /// Part of the footprint is off the map
    OffMap,
    /// Part of the footprint is on a wall
    Blocked,
    /// Part of the footprint is covered by another entity (a monster or the player)
    Occupied,
}

/// The whole state of a game in progress
///
/// The map and what is on it are kept apart: `level` is the terrain (walls, floors, doors), and
/// `world` holds the entities that stand on it or are carried.
pub struct GameState {
    /// The ECS store: every entity with its components.
    /// Despite the name, it is not the map; that is `level`.
    pub world: hecs::World,
    /// The player's entity in `world`
    pub player: hecs::Entity,
    /// The current level's terrain: its tiles and rooms
    /// TODO this will be ALL the levels.
    pub level: level::Level,
    /// The random number generator. Everything random draws from it in a fixed order.
    pub rng: GameRng,
    /// The `rng` seed.
    pub seed: u64,
    /// Current dungeon depth, 1 to `MAX_DEPTH`; decides which monsters appear
    pub depth: i32,
    /// Every kill so far (kept across levels, so dead uniques stay dead)
    pub kills: KillLog,
    /// Monster species and item kinds (the built-in data, or test fixtures)
    pub bestiary: &'static Bestiary,
    /// What building the current level did (terrain, player start, monsters)
    pub report: LevelReport,
}

/// What building the current level did, for tests and debugging. Each step that builds a level
/// returns a report of its own, and this keeps the latest of each; items will add theirs.
///
/// Tests check the finished state (the tiles, the entities in the world) directly, and use the
/// reports for what that state can't show: doorways and hallways, how many monsters were asked
/// for, the order they were placed in, and what didn't fit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelReport {
    /// The level generator's report (`levelgen`)
    pub terrain: GenerationReport,
    /// Where the player was placed when the level was made
    pub player_start: Pos,
    /// The latest population report (`populate`); repopulating replaces it
    pub population: PopulationReport,
}

impl GameState {
    /// Starts a new game with the built-in bestiary
    ///
    /// * `seed` (`u64`) - Seed for the whole game; the same seed gives the same game
    pub fn new_game(seed: u64) -> Self {
        Self::new_game_with(seed, Bestiary::builtin())
    }

    /// Starts a new game at depth 1: seeds the RNG, generates a default-size level, places the
    /// player on a floor tile, and fills the level with monsters
    ///
    /// * `seed` (`u64`) - Seed for the whole game; the same seed gives the same game
    /// * `bestiary` (`&'static Bestiary`) - Monster and item data
    pub fn new_game_with(seed: u64, bestiary: &'static Bestiary) -> Self {
        let mut rng = GameRng::seed_from_u64(seed);
        let mut level = level::Level::default_size();
        let mut world = hecs::World::new();
        // Placeholder position; place_player moves the player onto a floor tile right away.
        let player = player::spawn_player(&mut world, Pos::new(0, 0));
        let kills = KillLog::default();
        let terrain = level.generate(&mut rng);
        let mut game = GameState {
            world,
            player,
            level,
            rng,
            seed,
            depth: 1,
            kills,
            bestiary,
            report: LevelReport {
                terrain,
                ..LevelReport::default()
            },
        };
        game.place_player();
        game.report.population = populate::populate(&mut game);
        game
    }

    /// Replaces the level with one generated from `seed`, moves the player onto one of its
    /// floor tiles, and fills it with monsters for the current depth
    ///
    /// * `seed` (`u64`) - The new seed
    pub fn regenerate(&mut self, seed: u64) {
        self.seed = seed;
        self.rng = GameRng::seed_from_u64(seed);
        self.report.terrain = self.level.generate(&mut self.rng);
        self.place_player();
        // `populate` clears the old level's monsters before placing new ones.
        self.report.population = populate::populate(self);
    }

    /// Sets the depth (clamped to 1 to `MAX_DEPTH`) and refills the level with monsters, like a
    /// bonfire rest: regulars respawn, dead uniques don't. Only the population part of `report`
    /// changes.
    ///
    /// * `depth` (`i32`) - The depth to fill for
    pub fn repopulate(&mut self, depth: i32) {
        self.depth = depth.clamp(1, MAX_DEPTH);
        self.report.population = populate::populate(self);
    }

    /// Returns the player's position
    ///
    /// # Panics
    ///
    /// Panics if the player entity has no `Position`. It gets one when it is spawned and never
    /// loses it, so that would be a bug.
    pub fn player_pos(&self) -> Pos {
        self.world
            .get::<&Position>(self.player)
            .expect("the player always has a Position")
            .0
    }

    /// Moves the player to `pos` without any checks (callers decide whether the move is allowed)
    ///
    /// * `pos` (`Pos`) - The new position
    fn set_player_pos(&mut self, pos: Pos) {
        let mut position = self
            .world
            .get::<&mut Position>(self.player)
            .expect("the player always has a Position");
        position.0 = pos;
    }

    /// Returns the entity whose footprint covers `pos` (the player or a monster), if any
    ///
    /// Footprints never overlap, so at most one entity covers a tile.
    ///
    /// * `pos` (`Pos`) - The tile to look at
    pub fn entity_at(&self, pos: Pos) -> Option<hecs::Entity> {
        self.world
            .query::<(hecs::Entity, &Position, &Footprint)>()
            .iter()
            .find(|(_, origin, footprint)| footprint.covers(origin.0, pos))
            .map(|(entity, _, _)| entity)
    }

    /// Returns the monster whose footprint covers `pos`, if any
    ///
    /// * `pos` (`Pos`) - The tile to look at
    pub fn monster_at(&self, pos: Pos) -> Option<hecs::Entity> {
        self.entity_at(pos)
            .filter(|&entity| self.world.get::<&Monster>(entity).is_ok())
    }

    /// Returns every monster, sorted by entity id so callers loop in the same order every time
    pub fn monsters(&self) -> Vec<hecs::Entity> {
        let mut monsters: Vec<hecs::Entity> = self
            .world
            .query::<(hecs::Entity, &Monster)>()
            .iter()
            .map(|(entity, _)| entity)
            .collect();
        monsters.sort();
        monsters
    }

    /// Checks that a footprint anchored at `pos` would be on the map, on open tiles (floor or
    /// door), and not on top of any entity
    ///
    /// * `footprint` (`Footprint`) - The tiles to check
    /// * `pos` (`Pos`) - Top-left tile
    fn check_space(&self, footprint: Footprint, pos: Pos) -> Result<(), PlaceError> {
        for tile in footprint.tiles(pos) {
            if !self.level.in_bounds(tile) {
                return Err(PlaceError::OffMap);
            }
            if !self.level.is_passable(tile) {
                return Err(PlaceError::Blocked);
            }
            if self.entity_at(tile).is_some() {
                return Err(PlaceError::Occupied);
            }
        }
        Ok(())
    }

    /// Spawns a monster of `species` with its top-left tile at `pos`, if there is room
    ///
    /// Used by the wizard tools, which may place anything: doors count as open, and uniques
    /// aren't checked at all, so ten Azogs, or one that already died, are fine. Level population
    /// has stricter rules (`populate.rs`).
    ///
    /// * `species` (`SpeciesId`) - What to spawn
    /// * `pos` (`Pos`) - Top-left tile of its footprint
    pub fn wizard_place_monster(
        &mut self,
        species: SpeciesId,
        pos: Pos,
    ) -> Result<hecs::Entity, PlaceError> {
        self.check_space(self.bestiary.get(species).footprint, pos)?;
        Ok(spawn::spawn_monster(
            &mut self.world,
            self.bestiary,
            species,
            pos,
            &mut self.rng,
        ))
    }

    /// Kills a monster: records the kill at the current depth, then removes the monster and
    /// every item it wields, wears or carries. Returns false if `entity` isn't a monster.
    ///
    /// Items vanish with the monster for now; dropping them on the floor comes with combat.
    ///
    /// * `entity` (`hecs::Entity`) - The monster
    /// * `killer` (`Killer`) - Who killed it
    pub fn kill_monster(&mut self, entity: hecs::Entity, killer: Killer) -> bool {
        let Ok(species) = self.world.get::<&Monster>(entity).map(|m| m.species) else {
            return false;
        };
        let unique = self.bestiary.get(species).unique;
        self.kills.record(species, unique, self.depth, killer);
        spawn::despawn_with_items(&mut self.world, entity);
        true
    }

    /// Removes every monster and the items they carry (the player stays)
    pub fn clear_monsters(&mut self) {
        // Collect first: the world can't change while a query is borrowing it.
        for monster in self.monsters() {
            spawn::despawn_with_items(&mut self.world, monster);
        }
    }

    /// Applies an action to the game; returns true if it happened (a blocked move returns false)
    ///
    /// * `action` (`Action`) - The action to apply
    pub fn apply_action(&mut self, action: Action) -> bool {
        match action {
            Action::Move(dir) => {
                let target = self.player_pos().step(dir, 1);
                if self.level.is_passable(target) && self.monster_at(target).is_none() {
                    self.set_player_pos(target);
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Moves the player onto a random floor tile of the current level, drawn from the game RNG,
    /// and records it as the level's start in `report`
    fn place_player(&mut self) {
        let pos = self
            .level
            .random_floor_pos(&mut self.rng)
            .expect("generated level has a floor tile");
        self.set_player_pos(pos);
        self.report.player_start = pos;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::Player;
    use crate::direction::Direction;
    use crate::level::TileType;
    use proptest::prelude::{any, prop_assert, prop_assert_eq, proptest, ProptestConfig};
    use proptest::sample::{select, Index};
    use proptest::test_runner::TestCaseError;

    // Hand-built level for the movement property test: every corner is a door and every edge
    // has open tiles, so moves off the map are tried from floor and door tiles alike.
    const EDGE_FIXTURE: [&str; 4] = ["+.#.+", ".#..#", "#..#.", "+.#.+"];

    /// Returns the tile type under the player
    ///
    /// * `game` (`&GameState`) - The game to inspect
    fn tile_under_player(game: &GameState) -> Option<TileType> {
        game.level.get(game.player_pos()).map(|t| t.tile_type)
    }

    /// Builds a game on a hand-written level with the player at `start`
    ///
    /// * `rows` (`&[&str]`) - The map, top row first (see `Level::from_ascii`)
    /// * `start` (`Pos`) - Where the player stands
    fn game_on(rows: &[&str], start: Pos) -> GameState {
        let mut world = hecs::World::new();
        let player = player::spawn_player(&mut world, start);
        GameState {
            world,
            player,
            level: level::Level::from_ascii(rows),
            rng: GameRng::seed_from_u64(0),
            seed: 0,
            depth: 1,
            kills: KillLog::default(),
            bestiary: Bestiary::builtin(),
            report: LevelReport::default(),
        }
    }

    /// Puts the player on an open tile, moves once, and checks the move against the open-tile rule
    ///
    /// * `game` (`&mut GameState`) - The game to move in; only the player's position is changed
    /// * `start` (`Index`) - Picks the start tile from the level's open tiles in row-major order
    /// * `dir` (`Direction`) - Direction to move in
    /// * `label` (`&str`) - Names the level (seed or fixture) in failure messages
    fn check_move(
        game: &mut GameState,
        start: Index,
        dir: Direction,
        label: &str,
    ) -> Result<(), TestCaseError> {
        // Every tile a monster covers, worked out here rather than with entity_at so the test
        // doesn't trust the code it checks.
        let covered: Vec<Pos> = game
            .world
            .query::<(&Monster, &Position, &Footprint)>()
            .iter()
            .flat_map(|(_, origin, footprint)| footprint.tiles(origin.0).collect::<Vec<_>>())
            .collect();
        let open: Vec<Pos> = game
            .level
            .positions()
            .filter(|&p| game.level.is_passable(p) && !covered.contains(&p))
            .collect();
        prop_assert!(
            !open.is_empty(),
            "{label}: level has no open tile\n{}",
            game.level.to_ascii()
        );
        let from = open[start.index(open.len())];
        game.set_player_pos(from);

        let target = from.step(dir, 1);
        // Checked from the tile type directly. Don't use tile_open, might hide a bug.
        let target_open = matches!(
            game.level.get(target).map(|t| t.tile_type),
            Some(TileType::Floor | TileType::Door)
        ) && !covered.contains(&target);
        let expected = if target_open { target } else { from };

        let moved = game.apply_action(Action::Move(dir));
        let describe = || {
            format!(
                "{label}\nstart: {from:?}, dir: {dir:?}, target: {target:?}\n{}",
                game.level.to_ascii()
            )
        };
        prop_assert_eq!(
            moved,
            target_open,
            "apply returned the wrong result\n{}",
            describe()
        );
        prop_assert_eq!(
            game.player_pos(),
            expected,
            "player ended up in the wrong place\n{}",
            describe()
        );
        Ok(())
    }

    /// Moving onto a floor tile succeeds and moves the player
    #[test]
    fn test_apply_move_onto_floor() {
        let mut game = game_on(&["###", "#..", "###"], Pos::new(1, 1));
        assert!(game.apply_action(Action::Move(Direction::Right)));
        assert_eq!(game.player_pos(), Pos::new(2, 1));
    }

    /// Moving diagonally onto a door tile succeeds and moves the player
    #[test]
    fn test_apply_move_onto_door() {
        let mut game = game_on(&["..+", "...", "..."], Pos::new(1, 1));
        assert!(game.apply_action(Action::Move(Direction::UpRight)));
        assert_eq!(game.player_pos(), Pos::new(2, 0));
    }

    /// Moving into a wall fails and leaves the player in place
    #[test]
    fn test_apply_move_blocked_by_wall() {
        let mut game = game_on(&["###", "#.#", "###"], Pos::new(1, 1));
        for dir in Direction::ALL {
            assert!(
                !game.apply_action(Action::Move(dir)),
                "moved {dir:?} into a wall"
            );
            assert_eq!(game.player_pos(), Pos::new(1, 1));
        }
    }

    /// Moving off the edge of the map fails and leaves the player in place
    #[test]
    fn test_apply_move_blocked_at_map_edge() {
        let mut game = game_on(&["..", ".."], Pos::new(0, 0));
        for dir in [Direction::Up, Direction::Left, Direction::UpLeft] {
            assert!(
                !game.apply_action(Action::Move(dir)),
                "moved {dir:?} off the map"
            );
            assert_eq!(game.player_pos(), Pos::new(0, 0));
        }
    }

    /// new_game records the seed, generates rooms, and puts the player on a floor tile
    #[test]
    fn test_new_game_places_player_on_floor() {
        let game = GameState::new_game(0);
        assert_eq!(game.seed, 0);
        assert!(!game.level.rooms.is_empty());
        assert_eq!(tile_under_player(&game), Some(TileType::Floor));
    }

    /// regenerate updates the seed, matches a fresh game from that seed, and re-places the player
    #[test]
    fn test_regenerate_matches_new_game() {
        let mut game = GameState::new_game(0);
        game.regenerate(1);
        let fresh = GameState::new_game(1);
        assert_eq!(game.seed, 1);
        assert_eq!(game.level.tiles, fresh.level.tiles);
        assert_eq!(game.level.rooms, fresh.level.rooms);
        assert_eq!(game.player_pos(), fresh.player_pos());
        assert_eq!(tile_under_player(&game), Some(TileType::Floor));
    }

    /// A bestiary with a 1x1 `small` and a 2x2 `big` species (no items), built once
    fn footprint_fixture() -> &'static Bestiary {
        static FIXTURE: std::sync::OnceLock<Bestiary> = std::sync::OnceLock::new();
        FIXTURE.get_or_init(|| {
            let monsters = r##"
[family]
id = "blob"
name = "Blobs"
mythology = "common"
glyph = "b"
color = "#ffffff"
tile = 0
body = "ooze"
size = "small"
uses_items = false
intelligence = "brainless"
alignment = 0

[[tier]]
id = "small"
name = "small blob"
depth = [1, 50]
frequency = 1
hp = 5
description = "test"

[[tier]]
id = "big"
name = "big blob"
depth = [1, 50]
frequency = 1
hp = 5
footprint = [2, 2]
description = "test"
"##;
            let folk = r##"
[family]
id = "folk"
name = "Folk"
mythology = "common"
glyph = "p"
color = "#ffffff"
tile = 0
body = "humanoid"
size = "medium"
uses_items = true
intelligence = "human"
alignment = 0

[[unique]]
id = "boss"
name = "The Boss"
depth = [1, 49]
hp = 40
gear = [{ slot = "weapon", one_of = ["sword"], chance = 100 }]
carry = [{ one_of = ["potion"], chance = 100 }]
description = "test"
"##;
            let items = r##"
[[weapon]]
id = "sword"
name = "sword"
glyph = "|"
color = "#ffffff"
tile = 0
damage = "1d6"

[[potion]]
id = "potion"
name = "potion"
glyph = "!"
color = "#ffffff"
tile = 0
effect = "heal"
"##;
            Bestiary::from_sources(
                &[("blobs.toml", monsters), ("folk.toml", folk)],
                &[("items.toml", items)],
            )
            .unwrap()
        })
    }

    /// The wizard can place a unique several times over, and again after it has died
    #[test]
    fn wizard_places_any_unique() {
        let mut game = game_on(&["......", "......"], Pos::new(0, 0));
        game.bestiary = footprint_fixture();
        let boss = game.bestiary.id("boss").unwrap();
        let first = game.wizard_place_monster(boss, Pos::new(1, 0)).unwrap();
        for x in 2..6 {
            assert!(game.wizard_place_monster(boss, Pos::new(x, 0)).is_ok());
        }
        assert_eq!(game.monsters().len(), 5);
        assert!(game.kill_monster(first, Killer::Player));
        assert!(game.kills.is_dead(boss));
        assert!(game.wizard_place_monster(boss, Pos::new(1, 1)).is_ok());
    }

    /// Killing the boss removes it, its sword and its potion, and the kill log records it
    #[test]
    fn killing_removes_carried_items() {
        let mut game = game_on(&["......", "......"], Pos::new(0, 0));
        game.bestiary = footprint_fixture();
        game.depth = 7;
        let boss = game.bestiary.id("boss").unwrap();
        let monster = game.wizard_place_monster(boss, Pos::new(2, 0)).unwrap();
        assert_eq!(game.world.len(), 4, "player, boss, sword, potion");
        assert!(game.kill_monster(monster, Killer::Player));
        assert_eq!(game.world.len(), 1, "only the player is left");
        let death = game.kills.death_of(boss).expect("the boss is dead");
        assert_eq!((death.depth, death.killer), (7, Killer::Player));
        assert!(!game.kill_monster(monster, Killer::Player), "already gone");
        assert!(
            !game.kill_monster(game.player, Killer::Player),
            "not a monster"
        );
    }

    /// New games and regenerated levels start with monsters
    #[test]
    fn new_levels_have_monsters() {
        let mut game = GameState::new_game(11);
        assert!(!game.monsters().is_empty());
        game.regenerate(12);
        assert!(!game.monsters().is_empty());
    }

    /// Repopulating clamps the depth into the dungeon
    #[test]
    fn repopulate_clamps_depth() {
        let mut game = GameState::new_game(11);
        game.repopulate(99);
        assert_eq!(game.depth, MAX_DEPTH);
        game.repopulate(-3);
        assert_eq!(game.depth, 1);
    }

    /// A 2x2 monster is found on all four of its tiles and nowhere else; the player on its own
    #[test]
    fn entity_at_covers_footprints() {
        let mut game = game_on(&["......", "......", "......", "......"], Pos::new(0, 0));
        game.bestiary = footprint_fixture();
        let big = game.bestiary.id("big").unwrap();
        let monster = game.wizard_place_monster(big, Pos::new(2, 1)).unwrap();
        for pos in game.level.positions().collect::<Vec<_>>() {
            let expected = if (2..4).contains(&pos.x) && (1..3).contains(&pos.y) {
                Some(monster)
            } else if pos == Pos::new(0, 0) {
                Some(game.player)
            } else {
                None
            };
            assert_eq!(game.entity_at(pos), expected, "{pos:?}");
        }
        assert_eq!(game.monster_at(Pos::new(0, 0)), None);
        assert_eq!(game.monster_at(Pos::new(3, 2)), Some(monster));
    }

    /// Placing fails off the map, on walls, over the player and over another monster, checking
    /// every footprint tile; a door counts as open
    #[test]
    fn place_rejects_walls_occupied_and_player() {
        let rows = ["......", "...#..", "......", "....+."];
        let mut game = game_on(&rows, Pos::new(0, 0));
        game.bestiary = footprint_fixture();
        let small = game.bestiary.id("small").unwrap();
        let big = game.bestiary.id("big").unwrap();

        assert_eq!(
            game.wizard_place_monster(big, Pos::new(5, 0)),
            Err(PlaceError::OffMap)
        );
        assert_eq!(
            game.wizard_place_monster(big, Pos::new(-1, 0)),
            Err(PlaceError::OffMap)
        );
        // The wall at (3, 1) is under the footprint's top-right tile.
        assert_eq!(
            game.wizard_place_monster(big, Pos::new(2, 1)),
            Err(PlaceError::Blocked)
        );
        assert_eq!(
            game.wizard_place_monster(small, Pos::new(3, 1)),
            Err(PlaceError::Blocked)
        );
        // The player at (0, 0) is under the footprint's top-left tile.
        assert_eq!(
            game.wizard_place_monster(big, Pos::new(0, 0)),
            Err(PlaceError::Occupied)
        );

        game.wizard_place_monster(small, Pos::new(1, 3)).unwrap();
        // The small monster is under the big one's bottom-right tile.
        assert_eq!(
            game.wizard_place_monster(big, Pos::new(0, 2)),
            Err(PlaceError::Occupied)
        );
        // The big monster at (4, 2) stands on the door at (4, 3) with its bottom-left tile.
        assert!(game.wizard_place_monster(big, Pos::new(4, 2)).is_ok());
        assert_eq!(game.monsters().len(), 2);
    }

    /// Walking into any tile of a monster is blocked
    #[test]
    fn test_apply_move_blocked_by_monster() {
        let mut game = game_on(&["....", "....", "...."], Pos::new(0, 1));
        game.bestiary = footprint_fixture();
        let big = game.bestiary.id("big").unwrap();
        game.wizard_place_monster(big, Pos::new(1, 0)).unwrap();
        assert!(!game.apply_action(Action::Move(Direction::Right)));
        assert!(!game.apply_action(Action::Move(Direction::UpRight)));
        assert_eq!(game.player_pos(), Pos::new(0, 1));
        assert!(game.apply_action(Action::Move(Direction::Down)));
    }

    /// After a new game, a regenerated level and a repopulated one, the report's player start and
    /// monsters match what is actually on the level
    #[test]
    fn report_matches_level() {
        let check = |game: &GameState, label: &str| {
            let report = &game.report;
            assert_eq!(
                game.player_pos(),
                report.player_start,
                "{label}: player start"
            );
            let listed: Vec<hecs::Entity> = report
                .population
                .placements()
                .map(|placement| {
                    let monster = game.world.get::<&Monster>(placement.entity).unwrap();
                    let pos = game.world.get::<&Position>(placement.entity).unwrap().0;
                    assert_eq!(monster.species, placement.species, "{label}: species");
                    assert_eq!(pos, placement.pos, "{label}: position");
                    placement.entity
                })
                .collect();
            let mut listed_sorted = listed.clone();
            listed_sorted.sort();
            assert_eq!(
                listed_sorted,
                game.monsters(),
                "{label}: every monster is listed once"
            );
        };
        let mut game = GameState::new_game(3);
        check(&game, "new game");
        let start = game.report.player_start;
        game.repopulate(20);
        check(&game, "repopulated");
        assert_eq!(
            game.report.player_start, start,
            "repopulating keeps the start"
        );
        game.regenerate(4);
        check(&game, "regenerated");
    }

    /// A new game, and the same game after regenerating, hold exactly one player entity
    #[test]
    fn exactly_one_player() {
        let player_count = |game: &GameState| game.world.query::<&Player>().iter().count();
        let mut game = GameState::new_game(7);
        assert_eq!(player_count(&game), 1);
        assert!(game.world.get::<&Player>(game.player).is_ok());
        game.regenerate(8);
        assert_eq!(player_count(&game), 1);
        assert!(game.world.get::<&Player>(game.player).is_ok());
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// Two games started from the same seed have equal tiles, rooms, and player position
        #[test]
        fn same_seed_same_game(seed in any::<u64>()) {
            let a = GameState::new_game(seed);
            let b = GameState::new_game(seed);
            let describe = || {
                format!(
                    "seed: {seed}\nfirst:\n{}second:\n{}",
                    a.level.to_ascii(),
                    b.level.to_ascii()
                )
            };

            prop_assert_eq!(&a.level.tiles, &b.level.tiles, "tiles differ\n{}", describe());
            prop_assert_eq!(&a.level.rooms, &b.level.rooms, "rooms differ\n{}", describe());
            prop_assert_eq!(
                a.player_pos(),
                b.player_pos(),
                "player positions differ\n{}",
                describe()
            );
        }

        /// The player stands on a floor tile after new_game(a) and again after regenerate(b)
        #[test]
        fn player_starts_on_floor(a in any::<u64>(), b in any::<u64>()) {
            let mut game = GameState::new_game(a);
            prop_assert_eq!(
                tile_under_player(&game),
                Some(TileType::Floor),
                "player not on floor after new_game\nseed: {}\nplayer: {:?}\n{}",
                a,
                game.player_pos(),
                game.level.to_ascii()
            );

            game.regenerate(b);
            prop_assert_eq!(
                tile_under_player(&game),
                Some(TileType::Floor),
                "player not on floor after regenerate\nseeds: a = {}, b = {}\nplayer: {:?}\n{}",
                a,
                b,
                game.player_pos(),
                game.level.to_ascii()
            );
        }

        /// A move from a random open tile succeeds exactly when the target is on the map and open
        #[test]
        fn movement_respects_walls_and_edge(
            seed in any::<u64>(),
            start in any::<Index>(),
            dir in select(Direction::ALL.to_vec()),
        ) {
            let mut generated = GameState::new_game(seed);
            check_move(&mut generated, start, dir, &format!("seed: {seed}"))?;

            let mut fixture = game_on(&EDGE_FIXTURE, Pos::new(0, 0));
            check_move(&mut fixture, start, dir, "fixture: EDGE_FIXTURE")?;
        }
    }
}
