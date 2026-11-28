//! The running game: the current level, the player, and the random number generator.
//!
//! # Rules
//!
//! - The same seed always gives the same level and the same player start.
//!   (test: `same_seed_same_game`)
//! - After `new_game` and after `regenerate`, the player stands on a floor tile (never a door).
//!   (test: `player_starts_on_floor`)
//! - A move succeeds exactly when the target tile is on the map and open (floor or door);
//!   otherwise the player stays where they are. (test: `movement_respects_walls_and_edge`)

use crate::action::Action;
use crate::level;
use crate::player;
use crate::pos::Pos;
use rand::rngs::StdRng;
use rand::SeedableRng;

pub struct GameState {
    pub player: player::Player,
    pub level: level::Level,
    pub rng: StdRng,
    pub seed: u64,
}

impl GameState {
    /// Starts a new game: seeds the RNG, generates a default-size level, and places the player on a floor tile
    ///
    /// * `seed` (`u64`) - Seed for the whole game; the same seed gives the same level and start position
    pub fn new_game(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut level = level::Level::default_size();
        level.generate(&mut rng);
        let mut game = GameState {
            // Placeholder position; place_player moves the player onto a floor tile right away.
            player: player::Player::new(Pos::new(0, 0)),
            level,
            rng,
            seed,
        };
        game.place_player();
        game
    }

    /// Replaces the level with one generated from `seed` and moves the player onto one of its floor tiles
    ///
    /// * `seed` (`u64`) - The new seed
    pub fn regenerate(&mut self, seed: u64) {
        self.seed = seed;
        self.rng = StdRng::seed_from_u64(seed);
        self.level.generate(&mut self.rng);
        self.place_player();
    }

    /// Applies an action to the game; returns true if it happened (a blocked move returns false)
    ///
    /// * `action` (`Action`) - The action to apply
    pub fn apply_action(&mut self, action: Action) -> bool {
        match action {
            Action::Move(dir) => {
                let target = self.player.entity.pos.step(dir, 1);
                if self.level.is_passable(target) {
                    self.player.entity.pos = target;
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Moves the player onto a random floor tile of the current level, drawn from the game RNG
    fn place_player(&mut self) {
        self.player.entity.pos = self
            .level
            .random_floor_pos(&mut self.rng)
            .expect("generated level has a floor tile");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        game.level.get(game.player.entity.pos).map(|t| t.tile_type)
    }

    /// Builds a game on a hand-written level with the player at `start`
    ///
    /// * `rows` (`&[&str]`) - The map, top row first (see `Level::from_ascii`)
    /// * `start` (`Pos`) - Where the player stands
    fn game_on(rows: &[&str], start: Pos) -> GameState {
        GameState {
            player: player::Player::new(start),
            level: level::Level::from_ascii(rows),
            rng: StdRng::seed_from_u64(0),
            seed: 0,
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
        let open: Vec<Pos> = game
            .level
            .positions()
            .filter(|&p| game.level.is_passable(p))
            .collect();
        prop_assert!(
            !open.is_empty(),
            "{label}: level has no open tile\n{}",
            game.level.to_ascii()
        );
        let from = open[start.index(open.len())];
        game.player.entity.pos = from;

        let target = from.step(dir, 1);
        // Checked from the tile type directly. Don't use tile_open, might hide a bug.
        let target_open = matches!(
            game.level.get(target).map(|t| t.tile_type),
            Some(TileType::Floor | TileType::Door)
        );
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
            game.player.entity.pos,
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
        assert_eq!(game.player.entity.pos, Pos::new(2, 1));
    }

    /// Moving diagonally onto a door tile succeeds and moves the player
    #[test]
    fn test_apply_move_onto_door() {
        let mut game = game_on(&["..+", "...", "..."], Pos::new(1, 1));
        assert!(game.apply_action(Action::Move(Direction::UpRight)));
        assert_eq!(game.player.entity.pos, Pos::new(2, 0));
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
            assert_eq!(game.player.entity.pos, Pos::new(1, 1));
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
            assert_eq!(game.player.entity.pos, Pos::new(0, 0));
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
        assert_eq!(game.player.entity.pos, fresh.player.entity.pos);
        assert_eq!(tile_under_player(&game), Some(TileType::Floor));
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
                a.player.entity.pos,
                b.player.entity.pos,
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
                game.player.entity.pos,
                game.level.to_ascii()
            );

            game.regenerate(b);
            prop_assert_eq!(
                tile_under_player(&game),
                Some(TileType::Floor),
                "player not on floor after regenerate\nseeds: a = {}, b = {}\nplayer: {:?}\n{}",
                a,
                b,
                game.player.entity.pos,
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
