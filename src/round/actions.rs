//! Round actions and state transitions.
//!
//! This module defines the actions that can be taken during a round
//! and the pure transition functions that produce new states.

use crate::currency::{GlitchChips, MoonRocks};
use crate::level::{LevelAction, LevelNumber, LevelState, LevelTransitionResult};
use crate::orb::Orb;
use crate::shop::{PurchaseResult, ShopItemId};

use super::state::*;

// =============================================================================
// ROUND ACTIONS - Commands that trigger state transitions
// =============================================================================

/// Actions that can be taken during a round.
/// These compose level actions and add round-specific actions.
#[derive(Debug, Clone, PartialEq)]
pub enum RoundAction {
    /// Start the round (pay entry cost for Level 1)
    StartRound,

    /// Perform a level action (delegates to level state machine)
    LevelAction(LevelAction),

    /// Purchase an item from the shop
    ShopPurchase(ShopItemId),

    /// Exit the shop and proceed to next level
    ExitShop,
}

// =============================================================================
// ACTION VALIDATION
// =============================================================================

/// Error when an action cannot be performed in the current state
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoundActionError {
    /// Cannot start - not awaiting start
    NotAwaitingStart,
    /// Cannot start - insufficient Moon Rocks
    InsufficientFundsToStart { cost: u32, available: u32 },
    /// Cannot perform level action - not playing level
    NotPlayingLevel,
    /// Level action error (delegated)
    LevelError(crate::level::LevelActionError),
    /// Cannot shop - not in shopping phase
    NotShopping,
    /// Cannot afford shop item
    InsufficientChips { cost: u32, available: u32 },
    /// Shop item not found
    ShopItemNotFound(ShopItemId),
    /// Cannot exit shop - insufficient Moon Rocks for next level
    CannotAffordNextLevel { cost: u32, available: u32 },
    /// Round has ended
    RoundEnded,
}

impl From<crate::level::LevelActionError> for RoundActionError {
    fn from(err: crate::level::LevelActionError) -> Self {
        RoundActionError::LevelError(err)
    }
}

/// Check if an action is valid for the current round phase
pub fn validate_action(
    state: &RoundState,
    action: &RoundAction,
    moon_rocks: MoonRocks,
) -> Result<(), RoundActionError> {
    todo!("Implement action validation")
}

/// Check if round can be started
pub fn can_start_round(state: &RoundState, moon_rocks: MoonRocks) -> bool {
    match &state.phase {
        RoundPhase::AwaitingStart(s) => s.can_afford && moon_rocks.can_afford(s.entry_cost),
        _ => false,
    }
}

/// Check if a level action can be performed
pub fn can_do_level_action(state: &RoundState) -> bool {
    matches!(state.phase, RoundPhase::PlayingLevel(_))
}

/// Check if shopping actions can be performed
pub fn can_shop(state: &RoundState) -> bool {
    matches!(state.phase, RoundPhase::Shopping(_))
}

/// Check if shop can be exited (can afford next level)
pub fn can_exit_shop(state: &RoundState, moon_rocks: MoonRocks) -> bool {
    match &state.phase {
        RoundPhase::Shopping(s) => moon_rocks.can_afford(s.next_level_cost),
        _ => false,
    }
}

// =============================================================================
// STATE TRANSITION RESULT
// =============================================================================

/// Result of a round state transition.
/// Contains the new state and any side effects.
#[derive(Debug, Clone)]
pub struct RoundTransitionResult {
    /// The new round state
    pub new_state: RoundState,
    /// Side effects from the transition
    pub effects: Vec<RoundEffect>,
    /// Moon Rocks change (positive = earned, negative = spent)
    pub moon_rocks_delta: i32,
}

impl RoundTransitionResult {
    /// Create a new transition result
    pub fn new(new_state: RoundState) -> Self {
        Self {
            new_state,
            effects: Vec::new(),
            moon_rocks_delta: 0,
        }
    }

    /// Add an effect
    pub fn with_effect(mut self, effect: RoundEffect) -> Self {
        self.effects.push(effect);
        self
    }

    /// Set Moon Rocks delta
    pub fn with_moon_rocks_delta(mut self, delta: i32) -> Self {
        self.moon_rocks_delta = delta;
        self
    }
}

// =============================================================================
// ROUND EFFECTS - Side effects from transitions
// =============================================================================

/// Side effects from round transitions.
/// Used to communicate with the outer (game) state machine.
#[derive(Debug, Clone, PartialEq)]
pub enum RoundEffect {
    /// Round was started (Moon Rocks spent)
    RoundStarted { cost: u32 },

    /// Level was started (Moon Rocks spent)
    LevelStarted { level: LevelNumber, cost: u32 },

    /// Level was completed
    LevelCompleted { level: LevelNumber, points: u32 },

    /// Shop was entered
    ShopEntered { chips_available: GlitchChips },

    /// Item was purchased from shop
    ItemPurchased {
        item_id: ShopItemId,
        cost: u32,
        orb: Orb,
    },

    /// Shop was exited
    ShopExited { level_cost_paid: u32 },

    /// Player cashed out
    CashedOut {
        level: LevelNumber,
        moon_rocks: MoonRocks,
    },

    /// Player was forced to cash out
    ForcedCashOut {
        level: LevelNumber,
        moon_rocks: MoonRocks,
        unaffordable_cost: u32,
    },

    /// Round was lost
    RoundLost {
        level: LevelNumber,
        reason: RoundLossReason,
    },

    /// Round completed (any ending)
    RoundEnded { outcome: RoundOutcome },

    /// Delegated level effect
    LevelEffect(crate::level::LevelEffect),
}

// =============================================================================
// CORE TRANSITION FUNCTIONS
// =============================================================================

/// Apply an action to a round state, producing a new state and effects.
///
/// This is the main entry point for the round state machine.
pub fn apply_action(
    state: RoundState,
    action: RoundAction,
    moon_rocks: MoonRocks,
) -> Result<RoundTransitionResult, RoundActionError> {
    todo!("Implement main action dispatcher")
}

/// Start the round (transition from AwaitingStart to PlayingLevel)
pub fn process_start_round(
    state: RoundState,
    moon_rocks: MoonRocks,
) -> Result<RoundTransitionResult, RoundActionError> {
    todo!("Implement round start")
}

/// Process a level action (delegates to level state machine)
pub fn process_level_action(
    state: RoundState,
    action: LevelAction,
) -> Result<RoundTransitionResult, RoundActionError> {
    todo!("Implement level action delegation")
}

/// Process a shop purchase
pub fn process_shop_purchase(
    state: RoundState,
    item_id: ShopItemId,
) -> Result<RoundTransitionResult, RoundActionError> {
    todo!("Implement shop purchase")
}

/// Process exiting the shop
pub fn process_exit_shop(
    state: RoundState,
    moon_rocks: MoonRocks,
) -> Result<RoundTransitionResult, RoundActionError> {
    todo!("Implement shop exit")
}

// =============================================================================
// INTERNAL TRANSITION HELPERS
// =============================================================================

/// Handle level completion - transition to appropriate next state
fn handle_level_completion(
    state: RoundState,
    level_result: LevelTransitionResult,
    moon_rocks: MoonRocks,
) -> RoundTransitionResult {
    todo!("Implement level completion handling")
}

/// Transition from PlayingLevel to Shopping
fn transition_to_shopping(
    state: RoundState,
    glitch_chips: GlitchChips,
) -> RoundTransitionResult {
    todo!("Implement transition to shopping")
}

/// Transition from Shopping to PlayingLevel (next level)
fn transition_to_next_level(
    state: RoundState,
    moon_rocks: MoonRocks,
) -> RoundTransitionResult {
    todo!("Implement transition to next level")
}

/// Transition to round completed (cash out)
fn transition_to_completed(
    state: RoundState,
    cash_out_level: LevelNumber,
    points: u32,
) -> RoundTransitionResult {
    todo!("Implement transition to completed")
}

/// Transition to round lost
fn transition_to_lost(
    state: RoundState,
    level: LevelNumber,
    reason: RoundLossReason,
    points_lost: u32,
) -> RoundTransitionResult {
    todo!("Implement transition to lost")
}

/// Transition to forced cash out
fn transition_to_forced_cash_out(
    state: RoundState,
    level: LevelNumber,
    points: u32,
    unaffordable_cost: u32,
) -> RoundTransitionResult {
    todo!("Implement transition to forced cash out")
}

// =============================================================================
// STATE QUERY FUNCTIONS
// =============================================================================

/// Get available actions for the current state
pub fn available_actions(state: &RoundState, moon_rocks: MoonRocks) -> Vec<RoundAction> {
    todo!("Implement available actions query")
}

/// Get a summary of the current round state for display
pub fn get_round_summary(state: &RoundState, moon_rocks: MoonRocks) -> RoundSummary {
    todo!("Implement round summary")
}

/// Summary of round state for display
#[derive(Debug, Clone)]
pub struct RoundSummary {
    pub round_number: u8,
    pub phase_name: &'static str,
    pub current_level: Option<u8>,
    pub glitch_chips: u32,
    pub moon_rocks_earned: u32,
    pub costs_paid: u32,
    pub levels_completed: u8,
    pub is_in_progress: bool,
}

// =============================================================================
// ROUND INITIALIZATION
// =============================================================================

/// Initialize a new round
pub fn init_round(round_number: RoundNumber, moon_rocks: MoonRocks) -> RoundState {
    RoundState::new(round_number, moon_rocks)
}

/// Initialize round 1 (start of game)
pub fn init_round_one(moon_rocks: MoonRocks) -> RoundState {
    init_round(RoundNumber::one(), moon_rocks)
}

// =============================================================================
// AFFORDABILITY CHECKS
// =============================================================================

/// Check if player can afford to continue to next level after cashing out would be skipped
pub fn check_continue_affordability(
    current_level: LevelNumber,
    moon_rocks: MoonRocks,
) -> ContinueAffordability {
    todo!("Implement continue affordability check")
}

/// Result of affordability check
#[derive(Debug, Clone)]
pub struct ContinueAffordability {
    pub can_afford: bool,
    pub next_level_cost: u32,
    pub available_moon_rocks: u32,
    pub shortfall: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_round_action_variants() {
        let actions = [
            RoundAction::StartRound,
            RoundAction::LevelAction(LevelAction::DrawOrb),
            RoundAction::ShopPurchase(ShopItemId::new(0)),
            RoundAction::ExitShop,
        ];
        assert_eq!(actions.len(), 4);
    }
}
