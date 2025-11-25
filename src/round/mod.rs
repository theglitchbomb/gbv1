//! Round state machine - contains levels and shop phases.
//!
//! A round represents a complete attempt from Level 1 through up to Level 7,
//! including shop visits between levels.

pub mod actions;
pub mod state;

pub use actions::*;
pub use state::*;
