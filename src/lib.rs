//! # Glitch Bomb - Core Game Library
//!
//! This library implements the core game logic for Glitch Bomb,
//! a single-player score-based roguelike game.
//!
//! ## Architecture
//!
//! The game uses **Elm-style composable state machines** organized hierarchically:
//!
//! ```text
//! Game (5 rounds)
//! └── Round (7 levels max)
//!     ├── Level (draw orbs until milestone)
//!     │   ├── Drawing
//!     │   ├── MilestoneReached
//!     │   ├── Dead
//!     │   └── BagDepleted
//!     └── Shopping (between levels)
//! ```
//!
//! Each state machine follows these principles:
//! - **States** are immutable data structures (enums with data)
//! - **Actions** are commands that trigger transitions
//! - **Transition functions** are pure: `(State, Action) -> (State, Effects)`
//!
//! ## Module Organization
//!
//! - [`config`] - Game constants and configuration
//! - [`currency`] - Currency types (MoonRocks, GlitchChips, Points)
//! - [`orb`] - Orb types, bag mechanics, and effects
//! - [`shop`] - Shop system and pricing
//! - [`level`] - Level state machine (innermost)
//! - [`round`] - Round state machine (contains levels)
//! - [`game`] - Game state machine (outermost)
//! - [`leaderboard`] - Scoring and leaderboard
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use glitch_bomb::game::{GameState, GameAction, apply_action};
//!
//! // Create a new game
//! let mut state = GameState::new();
//!
//! // Start the game
//! let result = apply_action(state, GameAction::StartGame)?;
//! state = result.new_state;
//!
//! // Continue with game actions...
//! ```
//!
//! ## Game Flow
//!
//! 1. Create a `GameState::new()` starting with 1,000 Moon Rocks
//! 2. Apply `GameAction::StartGame` to begin Round 1
//! 3. Apply `GameAction::RoundAction(RoundAction::StartRound)` to pay entry and start Level 1
//! 4. Draw orbs with `LevelAction::DrawOrb` until milestone reached
//! 5. Choose `LevelAction::CashOut` or `LevelAction::Continue`
//! 6. If continuing, shop and proceed to next level
//! 7. Repeat until round ends, then start next round
//! 8. After 5 rounds, game is complete - final Moon Rocks = score

// =============================================================================
// MODULE DECLARATIONS
// =============================================================================

pub mod config;
pub mod currency;
pub mod game;
pub mod leaderboard;
pub mod level;
pub mod orb;
pub mod round;
pub mod shop;

// =============================================================================
// PRELUDE - Common re-exports for convenience
// =============================================================================

/// Prelude module for convenient imports.
///
/// ```rust,ignore
/// use glitch_bomb::prelude::*;
/// ```
pub mod prelude {
    // Currency types
    pub use crate::currency::{
        cash_out, convert_to_chips, CashOutResult, ContinueResult, GlitchChips, Health,
        MoonRocks, Multiplier, Points,
    };

    // Orb types
    pub use crate::orb::{DrawContext, Orb, OrbBag, OrbId, OrbInstance, PurchasedOrbs};

    // Shop types
    pub use crate::shop::{
        PricedShopItem, PurchaseResult, ShopAction, ShopCatalog, ShopItemDef, ShopItemId,
        ShopState, ShopTier,
    };

    // Level types
    pub use crate::level::{
        DrawRecord, DrawingState, LevelAction, LevelActionError, LevelEffect, LevelNumber,
        LevelOutcome, LevelPhase, LevelState, LevelStats, LevelSummary, LevelTransitionResult,
    };

    // Round types
    pub use crate::round::{
        RoundAction, RoundActionError, RoundEffect, RoundLossReason, RoundNumber, RoundOutcome,
        RoundPhase, RoundState, RoundStats, RoundSummary, RoundTransitionResult,
    };

    // Game types
    pub use crate::game::{
        get_full_summary, get_game_summary, GameAction, GameActionError, GameEffect,
        GameId, GamePhase, GameResult, GameSnapshot, GameState, GameStats, GameSummary,
        GameTransitionResult, FullGameSummary,
    };

    // Leaderboard types
    pub use crate::leaderboard::{
        EntryId, Leaderboard, LeaderboardEntry, LeaderboardQuery, LeaderboardStats, PlayerId,
        TimePeriod,
    };

    // Main transition functions
    pub use crate::game::apply_action as apply_game_action;
    pub use crate::game::init_game;
    pub use crate::level::apply_action as apply_level_action;
    pub use crate::round::apply_action as apply_round_action;

    // High-level API
    pub use crate::GameController;
    pub use crate::GameError;
}

// =============================================================================
// TOP-LEVEL CONVENIENCE RE-EXPORTS
// =============================================================================

// Re-export key types at crate root for convenience
pub use game::{GameAction, GameState};
pub use level::LevelAction;
pub use round::RoundAction;

// =============================================================================
// VERSION INFO
// =============================================================================

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Get the library version
pub const fn version() -> &'static str {
    VERSION
}

// =============================================================================
// ERROR TYPES
// =============================================================================

/// Combined error type for all game operations
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    /// Error at game level
    Game(game::GameActionError),
    /// Error at round level
    Round(round::RoundActionError),
    /// Error at level level
    Level(level::LevelActionError),
}

impl From<game::GameActionError> for GameError {
    fn from(err: game::GameActionError) -> Self {
        GameError::Game(err)
    }
}

impl From<round::RoundActionError> for GameError {
    fn from(err: round::RoundActionError) -> Self {
        GameError::Round(err)
    }
}

impl From<level::LevelActionError> for GameError {
    fn from(err: level::LevelActionError) -> Self {
        GameError::Level(err)
    }
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameError::Game(e) => write!(f, "Game error: {:?}", e),
            GameError::Round(e) => write!(f, "Round error: {:?}", e),
            GameError::Level(e) => write!(f, "Level error: {:?}", e),
        }
    }
}

impl std::error::Error for GameError {}

// =============================================================================
// HIGH-LEVEL API
// =============================================================================

/// High-level game controller that manages state transitions.
///
/// This provides a simpler API than working directly with state machines.
#[derive(Debug, Clone)]
pub struct GameController {
    state: GameState,
}

impl GameController {
    /// Create a new game controller
    pub fn new() -> Self {
        Self {
            state: GameState::new(),
        }
    }

    /// Create a GameController from an existing GameState.
    /// 
    /// Useful for restoring state or integrating with external frameworks
    /// like Bevy where state may be managed externally.
    /// 
    /// # Example
    /// 
    /// ```rust,ignore
    /// let state = GameState::new();
    /// let controller = GameController::from_state(state);
    /// ```
    pub fn from_state(state: GameState) -> Self {
        Self { state }
    }

    /// Get the current game state
    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Get a mutable reference to the current game state.
    /// 
    /// Use with caution - prefer using `apply_action` for state transitions
    /// to maintain proper effect generation.
    pub fn state_mut(&mut self) -> &mut GameState {
        &mut self.state
    }

    /// Apply a game action and return the effects.
    /// 
    /// This is the primary method for advancing game state. It validates
    /// the action, applies it, and returns any side effects.
    /// 
    /// # Example
    /// 
    /// ```rust,ignore
    /// let mut controller = GameController::new();
    /// let effects = controller.apply_action(GameAction::StartGame)?;
    /// for effect in effects {
    ///     // Handle effects (animations, sounds, etc.)
    /// }
    /// ```
    pub fn apply_action(
        &mut self,
        action: GameAction,
    ) -> Result<Vec<game::GameEffect>, game::GameActionError> {
        let result = game::apply_action(self.state.clone(), action)?;
        self.state = result.new_state;
        Ok(result.effects)
    }

    /// Get current Moon Rocks
    pub fn moon_rocks(&self) -> currency::MoonRocks {
        self.state.moon_rocks
    }

    /// Check if game is in progress
    pub fn is_in_progress(&self) -> bool {
        self.state.phase.is_in_progress()
    }

    /// Check if game is complete
    pub fn is_complete(&self) -> bool {
        self.state.is_complete()
    }

    /// Start a new game
    pub fn start_game(&mut self) -> Result<Vec<game::GameEffect>, GameError> {
        let result = game::apply_action(self.state.clone(), GameAction::StartGame)?;
        self.state = result.new_state;
        Ok(result.effects)
    }

    /// Draw an orb (when in a level)
    pub fn draw_orb(&mut self) -> Result<Vec<game::GameEffect>, GameError> {
        let action = GameAction::RoundAction(RoundAction::LevelAction(LevelAction::DrawOrb));
        let result = game::apply_action(self.state.clone(), action)?;
        self.state = result.new_state;
        Ok(result.effects)
    }

    /// Cash out (when at milestone)
    pub fn cash_out(&mut self) -> Result<Vec<game::GameEffect>, GameError> {
        let action = GameAction::RoundAction(RoundAction::LevelAction(LevelAction::CashOut));
        let result = game::apply_action(self.state.clone(), action)?;
        self.state = result.new_state;
        Ok(result.effects)
    }

    /// Continue to next level (when at milestone)
    pub fn continue_level(&mut self) -> Result<Vec<game::GameEffect>, GameError> {
        let action = GameAction::RoundAction(RoundAction::LevelAction(LevelAction::Continue));
        let result = game::apply_action(self.state.clone(), action)?;
        self.state = result.new_state;
        Ok(result.effects)
    }

    /// Purchase a shop item
    pub fn purchase_item(
        &mut self,
        item_id: shop::ShopItemId,
    ) -> Result<Vec<game::GameEffect>, GameError> {
        let action = GameAction::RoundAction(RoundAction::ShopPurchase(item_id));
        let result = game::apply_action(self.state.clone(), action)?;
        self.state = result.new_state;
        Ok(result.effects)
    }

    /// Exit the shop
    pub fn exit_shop(&mut self) -> Result<Vec<game::GameEffect>, GameError> {
        let action = GameAction::RoundAction(RoundAction::ExitShop);
        let result = game::apply_action(self.state.clone(), action)?;
        self.state = result.new_state;
        Ok(result.effects)
    }

    /// Start the next round
    pub fn start_next_round(&mut self) -> Result<Vec<game::GameEffect>, GameError> {
        let result = game::apply_action(self.state.clone(), GameAction::StartNextRound)?;
        self.state = result.new_state;
        Ok(result.effects)
    }

    /// Get available actions
    pub fn available_actions(&self) -> Vec<GameAction> {
        game::available_actions(&self.state)
    }

    /// Get game result (if complete)
    pub fn result(&self) -> Option<game::GameResult> {
        self.state.result()
    }
}

impl Default for GameController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_controller_new() {
        let controller = GameController::new();
        assert!(!controller.is_complete());
    }

    #[test]
    fn test_prelude_imports() {
        // This test just ensures the prelude compiles correctly
        use crate::prelude::*;

        let _rocks = MoonRocks::new(1000);
        let _chips = GlitchChips::new(50);
        let _points = Points::new(100);
    }
}
