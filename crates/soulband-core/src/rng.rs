//! The game's random number generator
//!
//! Soulband names its algorithm, ChaCha with 12 rounds (`chacha20::ChaCha12Rng`, pinned in the
//! workspace `Cargo.toml`), instead of using rand's `StdRng`. They are the same algorithm today,
//! and `StdRng` even wraps this exact type, but rand documents `StdRng` as not portable: "any
//! future library version may replace the algorithm". If that happened, every `--seed` would
//! give a different level, and saves made of a seed plus an action log (`docs/design.md`) would
//! replay into a different game. A generator named after its algorithm can't change under us.
//!
//! Like `StdRng`, it can't report the seed it started from, so `GameState` keeps the seed
//! separately.
//!
//! # Rules
//!
//! - `output_is_pinned`     A seed always produces the same numbers, on every machine. The first
//!                          numbers for seed 42 are pinned.
//! - `matches_old_std_rng`  It gives the same numbers `StdRng` did for the same seed, so seeds from
//!                          before the switch still give the same levels.

/// The random number generator every part of the game draws from
pub type GameRng = chacha20::ChaCha12Rng;

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{Rng, SeedableRng};

    #[test]
    fn output_is_pinned() {
        let mut rng = GameRng::seed_from_u64(42);
        let first: Vec<u64> = (0..3).map(|_| rng.next_u64()).collect();
        assert_eq!(first, PINNED_SEED_42);
    }

    /// The first three `next_u64` values for seed 42, recorded when the generator was pinned.
    /// If this test fails, the generator changed: every seed now gives different levels.
    const PINNED_SEED_42: [u64; 3] = [
        9713269763989775522,
        10011513049433592189,
        11740708795755607249,
    ];

    /// Only the switch from `StdRng` needed this. If a rand upgrade gives `StdRng` a new
    /// algorithm, this fails while `output_is_pinned` still passes; the test can then go.
    #[test]
    fn matches_old_std_rng() {
        for seed in [0, 1, 42, u64::MAX] {
            let mut ours = GameRng::seed_from_u64(seed);
            let mut std = rand::rngs::StdRng::seed_from_u64(seed);
            for _ in 0..100 {
                assert_eq!(ours.next_u64(), std.next_u64(), "seed {seed}");
            }
        }
    }
}
