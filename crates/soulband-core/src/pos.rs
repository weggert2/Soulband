//! A grid position in tile coordinates, and the arithmetic for moving between positions.
//!
//! `Pos` is the coordinate type threaded through the whole game. Keeping stepping and offset
//! arithmetic here (rather than scattered `x + dx` expressions) means movement always goes
//! through `Direction`'s deltas and stays consistent. `Pos` is `Copy` and cheap, so it is passed
//! by value everywhere.
//!
//! # Rules
//!
//! - `step_zero_is_identity`                  Stepping zero times in any direction leaves the
//!                                            position unchanged.
//! - `step_n_moves_n_deltas`                  Stepping `n` times moves by `n` times the direction's
//!                                            delta, for positive and negative `n`.
//! - `offset_from_added_to_other_gives_self`  Adding `a.offset_from(b)` back onto `b` recovers `a`.

use crate::direction::Direction;

/// A position on the dungeon grid, in tile coordinates
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    pub fn new(x: i32, y: i32) -> Self {
        Pos { x, y }
    }

    /// Returns the position `n` steps away in `dir`
    ///
    /// * `dir` (`Direction`) - Direction to step in
    /// * `n` (`i32`) - Number of steps (1 for a neighbour)
    pub fn step(self, dir: Direction, n: i32) -> Pos {
        let (dx, dy) = dir.delta();
        Pos::new(self.x + dx * n, self.y + dy * n)
    }

    /// Returns the offset that moves `other` onto `self` (`self - other`, per axis)
    ///
    /// * `other` (`Pos`) - The position to measure from
    pub fn offset_from(self, other: Pos) -> Pos {
        Pos::new(self.x - other.x, self.y - other.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that stepping zero times in any direction stays put
    #[test]
    fn step_zero_is_identity() {
        let p = Pos::new(3, -7);
        for d in Direction::ALL {
            assert_eq!(p.step(d, 0), p, "{d:?}");
        }
    }

    /// Checks that stepping `n` times moves by `n` times the direction's delta
    #[test]
    fn step_n_moves_n_deltas() {
        let p = Pos::new(10, 20);
        for d in Direction::ALL {
            let (dx, dy) = d.delta();
            for n in [1, 2, 5, -3] {
                assert_eq!(
                    p.step(d, n),
                    Pos::new(10 + dx * n, 20 + dy * n),
                    "{d:?} x {n}"
                );
            }
        }
    }

    /// Checks that adding `a.offset_from(b)` to `b` gives back `a`
    #[test]
    fn offset_from_added_to_other_gives_self() {
        let cases = [
            (Pos::new(0, 0), Pos::new(0, 0)),
            (Pos::new(5, 9), Pos::new(2, 3)),
            (Pos::new(-4, 7), Pos::new(6, -1)),
            (Pos::new(1, 1), Pos::new(30, 40)),
        ];
        for (a, b) in cases {
            let off = a.offset_from(b);
            assert_eq!(Pos::new(b.x + off.x, b.y + off.y), a, "{a:?} from {b:?}");
        }
    }
}
