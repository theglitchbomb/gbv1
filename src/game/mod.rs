//! Game state machine - the outermost state container.
//!
//! A game represents a complete play session of 5 rounds,
//! tracking the overall score and progression.

pub mod actions;
pub mod state;

pub use actions::*;
pub use state::*;
