//! Events for communicating between Bevy systems and the game state machine.

use bevy::prelude::*;
use glitch_bomb::game::GameEffect;
use glitch_bomb::shop::ShopItemId;
use glitch_bomb::{GameAction, LevelAction, RoundAction};

/// Event sent to request a game action be processed.
#[derive(Event, Message, Debug, Clone)]
pub struct SendGameAction(pub GameAction);

impl SendGameAction {
    pub fn new(action: GameAction) -> Self {
        Self(action)
    }
}

// Convenience constructors for common actions
impl SendGameAction {
    /// Start a new game
    pub fn start_game() -> Self {
        Self(GameAction::StartGame)
    }

    /// Start the next round
    pub fn start_next_round() -> Self {
        Self(GameAction::StartNextRound)
    }

    /// Quit the current game
    pub fn quit() -> Self {
        Self(GameAction::Quit)
    }

    /// Draw an orb (when playing a level)
    pub fn draw_orb() -> Self {
        Self(GameAction::RoundAction(RoundAction::LevelAction(
            LevelAction::DrawOrb,
        )))
    }

    /// Cash out at milestone
    pub fn cash_out() -> Self {
        Self(GameAction::RoundAction(RoundAction::LevelAction(
            LevelAction::CashOut,
        )))
    }

    /// Continue to next level at milestone
    pub fn continue_level() -> Self {
        Self(GameAction::RoundAction(RoundAction::LevelAction(
            LevelAction::Continue,
        )))
    }

    /// Exit the shop
    pub fn exit_shop() -> Self {
        Self(GameAction::RoundAction(RoundAction::ExitShop))
    }

    /// Purchase a shop item
    pub fn purchase_item(item_id: ShopItemId) -> Self {
        Self(GameAction::RoundAction(RoundAction::ShopPurchase(item_id)))
    }

    /// Start a round (when awaiting start)
    pub fn start_round() -> Self {
        Self(GameAction::RoundAction(RoundAction::StartRound))
    }
}

/// Event emitted when a game effect occurs.
///
/// Subscribe to this event to trigger animations, sounds, or other responses.
#[derive(Event, Message, Debug, Clone)]
pub struct GameEffectEvent(pub GameEffect);

impl GameEffectEvent {
    pub fn new(effect: GameEffect) -> Self {
        Self(effect)
    }

    /// Get the inner effect
    pub fn effect(&self) -> &GameEffect {
        &self.0
    }
}

/// Event emitted when an action fails.
///
/// Useful for showing error feedback in the UI.
#[derive(Event, Message, Debug, Clone)]
pub struct GameActionFailed {
    pub action: GameAction,
    pub error: String,
}

impl GameActionFailed {
    pub fn new(action: GameAction, error: impl Into<String>) -> Self {
        Self {
            action,
            error: error.into(),
        }
    }
}

/// Event to reset the game
#[derive(Event, Message, Debug, Clone, Default)]
pub struct ResetGame;
