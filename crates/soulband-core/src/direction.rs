//! The eight compass directions on the grid and how to step in them.
//!
//! Directions are the one place movement geometry is defined, so the rest of the game steps and
//! turns through `delta`/`opposite` instead of hand-writing `(dx, dy)` pairs. The y axis grows
//! downwards, matching the tile grid. `CARDINALS` and `ALL` are fixed-order arrays because level
//! generation iterates them, and keeping the order stable keeps generation deterministic.
//!
//! # Rules
//!
//! - `each_delta_is_one_step`                  Every direction's delta is a single Chebyshev step,
//!                                             and all eight deltas are distinct.
//! - `cardinals_are_axis_aligned_and_ordered`  The cardinals move along exactly one axis and are
//!                                             listed in the order Up, Down, Left, Right.
//! - `opposite_of_opposite_is_identity`        `opposite` is its own inverse and never maps a
//!                                             direction to itself.
//! - `opposite_delta_is_negated`               A direction's opposite has the negated delta.

/// One of the eight compass directions on the grid (y grows downwards)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

impl Direction {
    /// The four cardinal directions, in a fixed order (keeps generation deterministic)
    pub const CARDINALS: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    /// All eight directions
    pub const ALL: [Direction; 8] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
        Direction::UpLeft,
        Direction::UpRight,
        Direction::DownLeft,
        Direction::DownRight,
    ];

    /// Returns the (dx, dy) step for this direction
    pub fn delta(self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
            Direction::UpLeft => (-1, -1),
            Direction::UpRight => (1, -1),
            Direction::DownLeft => (-1, 1),
            Direction::DownRight => (1, 1),
        }
    }

    /// Returns the direction pointing the other way
    pub fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::UpLeft => Direction::DownRight,
            Direction::UpRight => Direction::DownLeft,
            Direction::DownLeft => Direction::UpRight,
            Direction::DownRight => Direction::UpLeft,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks every delta moves exactly one step (Chebyshev distance 1) and all eight differ
    #[test]
    fn each_delta_is_one_step() {
        for d in Direction::ALL {
            let (dx, dy) = d.delta();
            assert_eq!(dx.abs().max(dy.abs()), 1, "{d:?} is not a single step");
        }
        for (i, a) in Direction::ALL.iter().enumerate() {
            for b in &Direction::ALL[i + 1..] {
                assert_ne!(a.delta(), b.delta(), "{a:?} and {b:?} share a delta");
            }
        }
    }

    /// Checks cardinals move along exactly one axis, in the order Up, Down, Left, Right
    #[test]
    fn cardinals_are_axis_aligned_and_ordered() {
        assert_eq!(
            Direction::CARDINALS,
            [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right
            ]
        );
        for d in Direction::CARDINALS {
            let (dx, dy) = d.delta();
            assert_eq!(dx.abs() + dy.abs(), 1, "{d:?} is not cardinal");
        }
    }

    /// Checks that opposite is an involution and never returns the same direction
    #[test]
    fn opposite_of_opposite_is_identity() {
        for d in Direction::ALL {
            assert_eq!(d.opposite().opposite(), d);
            assert_ne!(d.opposite(), d);
        }
    }

    /// Checks the opposite direction's delta is the negated delta
    #[test]
    fn opposite_delta_is_negated() {
        for d in Direction::ALL {
            let (dx, dy) = d.delta();
            assert_eq!(d.opposite().delta(), (-dx, -dy), "{d:?}");
        }
    }
}
