//! Actions: the player's requested intents, which the core then accepts or rejects.
//!
//! An `Action` is only a request ("step left"), not a done deed. `GameState::apply_action`
//! decides whether it actually happens, so the rules for movement and blocking live there, not
//! on the action. Keeping actions as a small plain enum lets input handling (in the GUI) and the
//! core agree on a vocabulary without sharing any logic.
//!
//! # Rules
//!
//! - (no test)  An `Action` only describes an intent; whether it takes effect is decided by
//!              `GameState::apply_action`, not here.

use crate::direction::Direction;

/// Something the player asks to do; the core decides whether it happens
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Step one tile in a direction
    Move(Direction),
}
