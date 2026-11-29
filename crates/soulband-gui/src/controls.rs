//! Game keys: which keys were pressed this frame, and what each one does to the game
//!
//! Every key pressed in a frame is handled, not just one: two presses can land in the same frame
//! (fast typing, or a slow frame), and dropping one would lose a move. macroquad reports a frame's
//! presses as an unordered set, so they are sorted by key code first; that makes a frame's result
//! the same every run. Modifier keys on their own (Shift, Control, Alt, Super) are skipped: they
//! only change other keys, and would otherwise be reported as unhandled.
//!
//! The App doesn't call this while egui owns the keyboard (a text field has focus), so typing a
//! number into the wizard window doesn't also move the player.
//!
//! # Rules
//!
//! - `keys_are_sorted_and_modifiers_skipped`  A frame's keys are handled in key-code order whatever
//!                                            order they come in, without modifier keys.
//! - `every_key_in_a_frame_is_handled`        Two moves pressed in one frame both happen, in order.

use macroquad::input::KeyCode;
use soulband_core::action::Action;
use soulband_core::direction::Direction;
use soulband_core::game_state::GameState;

use crate::seed::{clock_seed, distinct_seed};

/// Returns the keys pressed this frame that the game should handle, in the order to handle them
pub fn pressed_keys() -> Vec<KeyCode> {
    game_keys(macroquad::input::get_keys_pressed())
}

/// Returns `keys` without modifier keys, sorted by key code so the order is the same every run
///
/// * `keys` (`impl IntoIterator<Item = KeyCode>`) - Keys pressed this frame, in any order
fn game_keys(keys: impl IntoIterator<Item = KeyCode>) -> Vec<KeyCode> {
    let mut keys: Vec<KeyCode> = keys.into_iter().filter(|&key| !is_modifier(key)).collect();
    // `KeyCode` isn't `Ord`, but it is a `u16` underneath, and that order is fixed.
    keys.sort_by_key(|&key| key as u16);
    keys
}

/// Returns true for keys that only change other keys: Shift, Control, Alt and Super
///
/// * `key` (`KeyCode`) - The key to check
fn is_modifier(key: KeyCode) -> bool {
    use KeyCode::*;
    matches!(
        key,
        LeftShift
            | RightShift
            | LeftControl
            | RightControl
            | LeftAlt
            | RightAlt
            | LeftSuper
            | RightSuper
    )
}

/// Handles this frame's keys, one after another
///
/// * `game` (`&mut GameState`) - The game state to update
/// * `wizard` (`bool`) - Whether wizard mode is on (`--wizard`)
/// * `keys` (`&[KeyCode]`) - This frame's keys, in order (from `pressed_keys`)
pub fn handle_keys(game: &mut GameState, wizard: bool, keys: &[KeyCode]) {
    for &key in keys {
        handle_key(game, wizard, key);
    }
}

/// Handles one key press
///
/// * `game` (`&mut GameState`) - The game state to update
/// * `wizard` (`bool`) - Whether wizard mode is on (`--wizard`)
/// * `key` (`KeyCode`) - The key that was pressed
fn handle_key(game: &mut GameState, wizard: bool, key: KeyCode) {
    use KeyCode::*;
    let dir = match key {
        Kp8 | Up => Direction::Up,
        Kp2 | Down => Direction::Down,
        Kp4 | Left => Direction::Left,
        Kp6 | Right => Direction::Right,
        Kp7 => Direction::UpLeft,
        Kp9 => Direction::UpRight,
        Kp1 => Direction::DownLeft,
        Kp3 => Direction::DownRight,

        // Wait/pass turn
        Kp5 => {
            // TODO: Implement turn passing/resting when turn system is added
            return;
        }

        // Wizard: regenerate the level from a fresh seed
        F5 => {
            if !wizard {
                report_wizard_only(key, "regenerate level");
                return;
            }
            let seed = distinct_seed(clock_seed(), game.seed);
            println!("Seed: {seed}");
            game.regenerate(seed);
            return;
        }

        // Unhandled keys
        _ => {
            // TODO: Log unhandled key to message log system once implemented
            println!("Unhandled key: {:?}", key);
            return;
        }
    };

    // The core decides whether the move happens (walls and map edges block it)
    game.apply_action(Action::Move(dir));
}

/// Prints that a wizard command's key was pressed outside wizard mode
///
/// * `key` (`KeyCode`) - The key that was pressed
/// * `command` (`&str`) - What the key does in wizard mode, e.g. "regenerate level"
fn report_wizard_only(key: KeyCode, command: &str) {
    // TODO: Show in the message log once it exists, like unhandled keys.
    println!("{key:?} ({command}) only in wizard mode");
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;

    #[test]
    fn keys_are_sorted_and_modifiers_skipped() {
        let sorted = game_keys([Up, Left]);
        assert_eq!(game_keys([Left, LeftShift, Up, RightControl]), sorted);
        assert_eq!(game_keys([RightAlt, Up, LeftSuper, Left]), sorted);
        assert!(sorted
            .windows(2)
            .all(|pair| pair[0] as u16 <= pair[1] as u16));
        assert!(game_keys([LeftShift, RightShift, LeftAlt, RightSuper]).is_empty());
    }

    #[test]
    fn every_key_in_a_frame_is_handled() {
        let moves = [
            (Up, Direction::Up),
            (Down, Direction::Down),
            (Left, Direction::Left),
            (Right, Direction::Right),
        ];
        let start = GameState::new_game(5).player_pos();
        // The first pair of moves that both succeed and end somewhere new (the same every run).
        for (first_key, first) in moves {
            for (second_key, second) in moves {
                let mut expected = GameState::new_game(5);
                let both_moved = expected.apply_action(Action::Move(first))
                    && expected.apply_action(Action::Move(second));
                if !both_moved || expected.player_pos() == start {
                    continue;
                }
                let mut game = GameState::new_game(5);
                handle_keys(&mut game, false, &[first_key, second_key]);
                assert_eq!(game.player_pos(), expected.player_pos());
                return;
            }
        }
        panic!("the player can't make two moves from the start");
    }
}
