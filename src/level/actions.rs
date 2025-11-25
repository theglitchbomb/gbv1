//! Level actions and state transitions.
//!
//! This module defines the actions that can be taken during a level
//! and the pure transition functions that produce new states.

use crate::currency::{GlitchChips, MoonRocks};
use crate::orb::{DrawContext, OrbBag, OrbInstance};
use crate::orb::effects::DrawResult;

use super::state::*;

// =============================================================================
// LEVEL ACTIONS - Commands that trigger state transitions
// =============================================================================

/// Actions that can be taken during a level.
#[derive(Debug, Clone, PartialEq)]
pub enum LevelAction {
    /// Draw a random orb from the bag
    DrawOrb,

    /// Cash out (only valid in MilestoneReached phase)
    CashOut,

    /// Continue to next level (only valid in MilestoneReached phase)
    Continue,
}

// =============================================================================
// ACTION VALIDATION
// =============================================================================

/// Error when an action cannot be performed in the current state
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelActionError {
    /// Cannot draw orb - not in drawing phase
    NotDrawingPhase,
    /// Cannot draw orb - bag is empty
    BagEmpty,
    /// Cannot cash out - not at milestone
    NotAtMilestone,
    /// Cannot continue - not at milestone
    CantContinue,
    /// Cannot continue - this is the final level
    FinalLevel,
    /// Level has already ended
    LevelEnded,
}

/// Check if an action is valid for the current level phase
pub fn validate_action(phase: &LevelPhase, action: &LevelAction) -> Result<(), LevelActionError> {
    todo!("Implement action validation")
}

/// Check if drawing is possible
pub fn can_draw(phase: &LevelPhase) -> bool {
    match phase {
        LevelPhase::Drawing(state) => !state.bag_empty(),
        _ => false,
    }
}

/// Check if cash out is possible
pub fn can_cash_out(phase: &LevelPhase) -> bool {
    matches!(phase, LevelPhase::MilestoneReached(_))
}

/// Check if continue is possible
pub fn can_continue(phase: &LevelPhase, level: LevelNumber) -> bool {
    matches!(phase, LevelPhase::MilestoneReached(_)) && !level.is_final()
}

// =============================================================================
// STATE TRANSITION RESULT
// =============================================================================

/// Result of a level state transition.
/// Contains the new state and any side effects that should occur.
#[derive(Debug, Clone)]
pub struct LevelTransitionResult {
    /// The new level state
    pub new_state: LevelState,
    /// Side effects from the transition
    pub effects: Vec<LevelEffect>,
}

impl LevelTransitionResult {
    /// Create a new transition result
    pub fn new(new_state: LevelState) -> Self {
        Self {
            new_state,
            effects: Vec::new(),
        }
    }

    /// Add an effect to the result
    pub fn with_effect(mut self, effect: LevelEffect) -> Self {
        self.effects.push(effect);
        self
    }

    /// Add multiple effects
    pub fn with_effects(mut self, effects: impl IntoIterator<Item = LevelEffect>) -> Self {
        self.effects.extend(effects);
        self
    }
}

// =============================================================================
// LEVEL EFFECTS - Side effects from transitions
// =============================================================================

/// Side effects that result from level transitions.
/// These are used to communicate with the outer (round) state machine.
#[derive(Debug, Clone, PartialEq)]
pub enum LevelEffect {
    /// An orb was drawn
    OrbDrawn(OrbInstance),

    /// Points were earned
    PointsEarned(u32),

    /// Damage was taken
    DamageTaken(u8),

    /// Health was restored
    HealthRestored(u8),

    /// Multiplier was increased
    MultiplierIncreased(f64),

    /// Glitch Chips were earned (directly from orb)
    ChipsEarned(u32),

    /// Moon Rocks were earned (directly from orb)
    MoonRocksEarned(u32),

    /// Milestone was reached
    MilestoneReached { points: u32, milestone: u32 },

    /// Player died
    PlayerDied { damage: u8 },

    /// Bag was depleted
    BagDepleted { points: u32, needed: u32 },

    /// Player cashed out
    CashedOut { moon_rocks: MoonRocks },

    /// Player continued to next level
    Continued { glitch_chips: GlitchChips },
}

// =============================================================================
// CORE TRANSITION FUNCTIONS
// =============================================================================

/// Apply an action to a level state, producing a new state and effects.
///
/// This is the main entry point for the level state machine.
/// It's a pure function - the same inputs always produce the same outputs.
pub fn apply_action(
    state: LevelState,
    action: LevelAction,
) -> Result<LevelTransitionResult, LevelActionError> {
    todo!("Implement main action dispatcher")
}

/// Process a draw action, returning the new state.
pub fn process_draw(state: LevelState) -> Result<LevelTransitionResult, LevelActionError> {
    todo!("Implement draw processing")
}

/// Process a cash out decision.
pub fn process_cash_out(state: LevelState) -> Result<LevelTransitionResult, LevelActionError> {
    todo!("Implement cash out processing")
}

/// Process a continue decision.
pub fn process_continue(state: LevelState) -> Result<LevelTransitionResult, LevelActionError> {
    todo!("Implement continue processing")
}

// =============================================================================
// INTERNAL TRANSITION HELPERS
// =============================================================================

/// Transition from Drawing to the appropriate next phase after a draw.
fn transition_after_draw(
    drawing_state: DrawingState,
    draw_result: DrawResult,
    level_number: LevelNumber,
    mut stats: LevelStats,
    mut chips_earned: GlitchChips,
    mut moon_rocks_earned: MoonRocks,
) -> (LevelState, Vec<LevelEffect>) {
    todo!("Implement post-draw transition logic")
}

/// Create a DrawRecord from a draw result
fn create_draw_record(
    orb: OrbInstance,
    drawing_state: &DrawingState,
    draw_result: &DrawResult,
) -> DrawRecord {
    todo!("Implement draw record creation")
}

/// Calculate the draw context for the current state
fn create_draw_context(state: &DrawingState) -> DrawContext {
    DrawContext::new(
        state.multiplier,
        state.orbs_remaining().saturating_sub(1), // After this draw
        state.bombs_consumed,
    )
}

// =============================================================================
// STATE QUERY FUNCTIONS
// =============================================================================

/// Get available actions for the current state
pub fn available_actions(state: &LevelState) -> Vec<LevelAction> {
    todo!("Implement available actions query")
}

/// Get a summary of the current level state for display
pub fn get_level_summary(state: &LevelState) -> LevelSummary {
    todo!("Implement level summary")
}

/// Summary of level state for display purposes
#[derive(Debug, Clone)]
pub struct LevelSummary {
    pub level_number: u8,
    pub points: u32,
    pub milestone: u32,
    pub health: u8,
    pub max_health: u8,
    pub multiplier: f64,
    pub orbs_remaining: usize,
    pub bombs_consumed: u32,
    pub phase_name: &'static str,
    pub is_in_progress: bool,
}

// =============================================================================
// LEVEL INITIALIZATION
// =============================================================================

/// Initialize a new level
pub fn init_level(level_number: LevelNumber, bag: OrbBag) -> LevelState {
    LevelState::new(level_number, bag)
}

/// Initialize level 1 with the starting bag
pub fn init_level_one() -> LevelState {
    let bag = OrbBag::starting_bag();
    init_level(LevelNumber::one(), bag)
}

/// Initialize a level with accumulated purchases
pub fn init_level_with_purchases(
    level_number: LevelNumber,
    purchased_orbs: &crate::orb::PurchasedOrbs,
) -> LevelState {
    let bag = purchased_orbs.build_bag();
    init_level(level_number, bag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_level_action_variants() {
        let actions = [
            LevelAction::DrawOrb,
            LevelAction::CashOut,
            LevelAction::Continue,
        ];
        assert_eq!(actions.len(), 3);
    }
}
