//! Core game resource that wraps the game state machine.

use bevy::prelude::*;
use glitch_bomb::currency::{GlitchChips, Health, MoonRocks, Multiplier, Points};
use glitch_bomb::game::{FullGameSummary, GamePhase, get_full_summary};
use glitch_bomb::level::LevelPhase;
use glitch_bomb::orb::OrbBag;
use glitch_bomb::round::{RoundNumber, RoundPhase};
use glitch_bomb::{GameAction, GameController, GameState};

/// Primary resource containing the game state machine.
///
/// All game logic flows through this resource:
/// - Send actions via `SendGameAction` events
/// - Read state via `Res<CoreGame>` in any system
/// - Effects are emitted as `GameEffectEvent` after actions
#[derive(Resource)]
pub struct CoreGame {
    /// The game controller from the core library
    controller: GameController,

    /// History of actions taken (useful for replay/debugging)
    action_history: Vec<GameAction>,
}

impl Default for CoreGame {
    fn default() -> Self {
        Self::new()
    }
}

impl CoreGame {
    /// Create a new game instance
    pub fn new() -> Self {
        Self {
            controller: GameController::new(),
            action_history: Vec::new(),
        }
    }

    /// Reset to a fresh game state
    pub fn reset(&mut self) {
        self.controller = GameController::new();
        self.action_history.clear();
    }

    // =========================================================================
    // State Access - Primary Interface
    // =========================================================================

    /// Get a reference to the underlying GameState
    pub fn state(&self) -> &GameState {
        self.controller.state()
    }

    /// Get the current game phase
    pub fn phase(&self) -> &GamePhase {
        &self.state().phase
    }

    /// Get a full summary of the current state (useful for UI)
    pub fn full_summary(&self) -> FullGameSummary {
        get_full_summary(self.state())
    }

    /// Get available actions for current state
    pub fn available_actions(&self) -> Vec<GameAction> {
        self.controller.available_actions()
    }

    // =========================================================================
    // Currency/Score Access
    // =========================================================================

    /// Get current Moon Rocks (primary currency/score)
    pub fn moon_rocks(&self) -> MoonRocks {
        self.state().moon_rocks
    }

    /// Get current Moon Rocks as u32
    pub fn moon_rocks_value(&self) -> u32 {
        self.state().moon_rocks.value()
    }

    // =========================================================================
    // Phase Queries
    // =========================================================================

    /// Check if game is in Ready phase (not started)
    pub fn is_ready(&self) -> bool {
        matches!(self.phase(), GamePhase::Ready)
    }

    /// Check if game is actively being played
    pub fn is_in_progress(&self) -> bool {
        self.phase().is_in_progress()
    }

    /// Check if game has ended
    pub fn is_ended(&self) -> bool {
        self.phase().is_ended()
    }

    /// Check if currently in a round
    pub fn is_in_round(&self) -> bool {
        matches!(self.phase(), GamePhase::RoundInProgress(_))
    }

    /// Check if between rounds
    pub fn is_between_rounds(&self) -> bool {
        matches!(self.phase(), GamePhase::BetweenRounds(_))
    }

    // =========================================================================
    // Round State Access
    // =========================================================================

    /// Get current round state (if in a round)
    pub fn round_state(&self) -> Option<&glitch_bomb::round::RoundState> {
        match self.phase() {
            GamePhase::RoundInProgress(rip) => Some(&rip.round_state),
            _ => None,
        }
    }

    /// Get current round number (if in a round)
    pub fn current_round(&self) -> Option<RoundNumber> {
        self.state().current_round()
    }

    /// Get current round phase (if in a round)
    pub fn round_phase(&self) -> Option<&RoundPhase> {
        self.round_state().map(|rs| &rs.phase)
    }

    /// Check if currently shopping
    pub fn is_shopping(&self) -> bool {
        matches!(self.round_phase(), Some(RoundPhase::Shopping(_)))
    }

    /// Check if currently playing a level
    pub fn is_playing_level(&self) -> bool {
        matches!(self.round_phase(), Some(RoundPhase::PlayingLevel(_)))
    }

    // =========================================================================
    // Level State Access
    // =========================================================================

    /// Get current level state (if playing a level)
    pub fn level_state(&self) -> Option<&glitch_bomb::level::LevelState> {
        match self.round_phase()? {
            RoundPhase::PlayingLevel(pls) => Some(&pls.level_state),
            _ => None,
        }
    }

    /// Get current level number (if playing a level)
    pub fn current_level(&self) -> Option<glitch_bomb::level::LevelNumber> {
        self.level_state().map(|ls| ls.level_number)
    }

    /// Get current level phase (if playing a level)
    pub fn level_phase(&self) -> Option<&LevelPhase> {
        self.level_state().map(|ls| &ls.phase)
    }

    /// Check if currently drawing orbs
    pub fn is_drawing(&self) -> bool {
        matches!(self.level_phase(), Some(LevelPhase::Drawing(_)))
    }

    /// Check if at milestone decision point
    pub fn is_at_milestone(&self) -> bool {
        matches!(self.level_phase(), Some(LevelPhase::MilestoneReached(_)))
    }

    // =========================================================================
    // Drawing State Access (when actively drawing orbs)
    // =========================================================================

    /// Get current points (if in a level)
    pub fn current_points(&self) -> Option<Points> {
        self.level_phase().map(|lp| lp.current_points())
    }

    /// Get current points as u32 (if in a level)
    pub fn current_points_value(&self) -> Option<u32> {
        self.current_points().map(|p| p.value())
    }

    /// Get current health (if drawing)
    pub fn current_health(&self) -> Option<Health> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(ds.health),
            LevelPhase::MilestoneReached(ms) => Some(ms.final_health),
            _ => None,
        }
    }

    /// Get current multiplier (if drawing)
    pub fn current_multiplier(&self) -> Option<Multiplier> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(ds.multiplier),
            LevelPhase::MilestoneReached(ms) => Some(ms.final_multiplier),
            _ => None,
        }
    }

    /// Get current orb bag (if drawing)
    pub fn current_bag(&self) -> Option<&OrbBag> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(&ds.bag),
            LevelPhase::MilestoneReached(ms) => Some(&ms.remaining_bag),
            _ => None,
        }
    }

    /// Get orbs remaining in bag
    pub fn orbs_remaining(&self) -> Option<usize> {
        self.current_bag().map(|b| b.len())
    }

    /// Get current milestone target (if in a level)
    pub fn current_milestone(&self) -> Option<u32> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(ds.milestone),
            LevelPhase::MilestoneReached(ms) => Some(ms.milestone),
            _ => None,
        }
    }

    /// Get points still needed to reach milestone
    pub fn points_needed(&self) -> Option<u32> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(ds.points_needed()),
            LevelPhase::MilestoneReached(_) => Some(0),
            _ => None,
        }
    }

    // =========================================================================
    // Shopping State Access
    // =========================================================================

    /// Get current Glitch Chips available for shopping
    pub fn shopping_chips(&self) -> Option<GlitchChips> {
        match self.round_phase()? {
            RoundPhase::Shopping(ss) => Some(ss.available_chips),
            _ => None,
        }
    }

    /// Get shop state (if shopping)
    pub fn shop_state(&self) -> Option<&glitch_bomb::shop::ShopState> {
        match self.round_phase()? {
            RoundPhase::Shopping(ss) => Some(&ss.shop),
            _ => None,
        }
    }

    /// Get next level cost (if shopping)
    pub fn next_level_cost(&self) -> Option<u32> {
        match self.round_phase()? {
            RoundPhase::Shopping(ss) => Some(ss.next_level_cost),
            _ => None,
        }
    }

    // =========================================================================
    // Internal Methods (used by systems)
    // =========================================================================

    /// Apply an action and return the effects.
    /// This is called by the action processing system.
    pub(crate) fn apply_action(
        &mut self,
        action: GameAction,
    ) -> Result<Vec<glitch_bomb::game::GameEffect>, glitch_bomb::game::GameActionError> {
        // Record action in history
        self.action_history.push(action.clone());

        // Apply to controller
        self.controller.apply_action(action)
    }

    /// Get action history
    pub fn action_history(&self) -> &[GameAction] {
        &self.action_history
    }
}
