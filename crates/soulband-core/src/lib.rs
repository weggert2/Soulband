//! Soulband game logic.
//!
//! Everything here is independent of the frontend: no windowing, input, or rendering.
//! The `soulband` binary reads input, calls into this crate, and draws the resulting state.

// First, so every module below can use its macros.
#[macro_use]
mod macros;

pub mod action;
pub mod balance;
pub mod body;
pub mod components;
pub mod data;
pub mod depth;
pub mod describe;
pub mod direction;
pub mod game_state;
pub mod kills;
pub mod level;
pub mod levelgen;
pub mod player;
pub mod populate;
pub mod pos;
pub mod rng;
pub mod spawn;
pub mod sprite;
