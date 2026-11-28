use macroquad::input::KeyCode;
use soulband_core::action::Action;
use soulband_core::direction::Direction;
use soulband_core::game_state::GameState;

use crate::seed::{clock_seed, distinct_seed};

/// Handles keyboard input.
///
/// * `game` (`&mut GameState`) - The game state to update
/// * `wizard` (`bool`) - Whether wizard mode is on (`--wizard`)
pub fn handle_input(game: &mut GameState, wizard: bool) {
    let Some(key) = macroquad::input::get_last_key_pressed() else {
        return; // No key pressed, skip processing
    };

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
