//! Seeds for level generation: one from the clock, and a nudge so a regenerate always changes seed
//!
//! The game prints every seed it uses (at startup and on each wizard regenerate), so any level
//! can be generated again with `--seed`.
//!
//! # Rules
//!
//! - `clock_seed_is_nonzero_after_epoch`        On a clock set after 1970 the clock seed is the
//!                                              non-zero count of nanoseconds since then.
//! - `distinct_seed_changes_equal_candidate`    A candidate equal to the current seed is changed
//!                                              (wrapping at `u64::MAX`), so a regenerate never
//!                                              rebuilds the same level.
//! - `distinct_seed_keeps_different_candidate`  A candidate that already differs is used as is.

use std::time::{SystemTime, UNIX_EPOCH};

/// Returns a seed taken from the system clock: nanoseconds since the Unix epoch
pub fn clock_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos() as u64)
}

/// Returns a `candidate` seed, nudged by one if it equals `current`,
/// so a regenerate always changes seed
///
/// * `candidate` (`u64`) - The proposed new seed, usually from [`clock_seed`]
/// * `current` (`u64`) - The seed of the level being replaced
pub fn distinct_seed(candidate: u64, current: u64) -> u64 {
    if candidate == current {
        candidate.wrapping_add(1)
    } else {
        candidate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a clock set after the epoch, the seed is the non-zero nanosecond count
    #[test]
    fn clock_seed_is_nonzero_after_epoch() {
        assert_ne!(clock_seed(), 0);
    }

    /// A candidate equal to the current seed is changed, including at `u64::MAX`
    #[test]
    fn distinct_seed_changes_equal_candidate() {
        for x in [0, 1, 42, u64::MAX - 1, u64::MAX] {
            assert_ne!(distinct_seed(x, x), x, "x = {x}");
        }
        assert_eq!(distinct_seed(u64::MAX, u64::MAX), 0);
    }

    /// A candidate that differs from the current seed is returned unchanged
    #[test]
    fn distinct_seed_keeps_different_candidate() {
        let pairs = [(0, 1), (1, 0), (0, u64::MAX), (u64::MAX, 0), (42, 7)];
        for (x, y) in pairs {
            assert_eq!(distinct_seed(x, y), x, "x = {x}, y = {y}");
        }
    }
}
