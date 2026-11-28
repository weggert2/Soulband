use crate::direction::Direction;

/// Something the player asks to do; the core decides whether it happens
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Step one tile in a direction
    Move(Direction),
}
