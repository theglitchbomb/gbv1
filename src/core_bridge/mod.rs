//! Bridge between Bevy and the Glitch Bomb core library.
//!
//! This module provides:
//! - `CoreGame` resource containing the game state machine
//! - Events for sending actions and receiving effects
//! - Systems for processing actions and syncing Bevy state
//! - `GameScreen` states that map to game phases

mod events;
mod game_screen;
mod plugin;
mod resources;
mod systems;

pub use events::{GameActionFailed, GameEffectEvent, ResetGame, SendGameAction};
pub use game_screen::GameScreen;
pub use plugin::CoreBridgePlugin;
pub use resources::CoreGame;
pub use systems::CoreGameSet;

// Re-export commonly used types from the core library for convenience
pub use glitch_bomb::game::{GameEffect, GamePhase};
pub use glitch_bomb::level::{LevelEffect, LevelNumber, LevelPhase};
pub use glitch_bomb::round::{RoundEffect, RoundNumber, RoundPhase};
pub use glitch_bomb::{GameAction, LevelAction, RoundAction};
