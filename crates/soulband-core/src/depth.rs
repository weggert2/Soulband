//! Dungeon depth: levels are numbered from 1 (just below town) to `MAX_DEPTH`
//!
//! # Rules
//!
//! - `range_contains_its_ends`  A depth range contains both of its ends and every depth between
//!                              them, and nothing else.

/// The deepest level.
pub const MAX_DEPTH: i32 = 50;

/// An inclusive range of depths, such as the levels a species can appear on
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DepthRange {
    /// Shallowest depth in the range
    pub min: i32,
    /// Deepest depth in the range
    pub max: i32,
}

impl DepthRange {
    /// Returns true if `depth` is inside the range (both ends included)
    ///
    /// * `depth` (`i32`) - The depth to check
    pub fn contains(self, depth: i32) -> bool {
        depth >= self.min && depth <= self.max
    }

    /// Returns the depth halfway through the range, rounded down (where the bestiary report
    /// measures a species)
    pub fn middle(self) -> i32 {
        (self.min + self.max) / 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A range holds its ends and the depths between them, and no others
    #[test]
    fn range_contains_its_ends() {
        let range = DepthRange { min: 3, max: 7 };
        for depth in 0..=10 {
            assert_eq!(range.contains(depth), (3..=7).contains(&depth), "{depth}");
        }
        assert_eq!(range.middle(), 5);
        assert!(DepthRange { min: 4, max: 4 }.contains(4));
    }
}
