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
    match (phase, action) {
        // DrawOrb is only valid in Drawing phase with non-empty bag
        (LevelPhase::Drawing(state), LevelAction::DrawOrb) => {
            if state.bag_empty() {
                Err(LevelActionError::BagEmpty)
            } else {
                Ok(())
            }
        }
        (_, LevelAction::DrawOrb) => Err(LevelActionError::NotDrawingPhase),
        
        // CashOut is only valid at milestone
        (LevelPhase::MilestoneReached(_), LevelAction::CashOut) => Ok(()),
        (_, LevelAction::CashOut) => Err(LevelActionError::NotAtMilestone),
        
        // Continue is only valid at milestone
        (LevelPhase::MilestoneReached(_), LevelAction::Continue) => Ok(()),
        (_, LevelAction::Continue) => Err(LevelActionError::CantContinue),
    }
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
    // Validate the action first
    validate_action(&state.phase, &action)?;
    
    // Dispatch based on action type
    match action {
        LevelAction::DrawOrb => process_draw(state),
        LevelAction::CashOut => process_cash_out(state),
        LevelAction::Continue => process_continue(state),
    }
}

/// Process a draw action, returning the new state.
pub fn process_draw(mut state: LevelState) -> Result<LevelTransitionResult, LevelActionError> {
    // Must be in Drawing phase
    let mut drawing_state = match state.phase {
        LevelPhase::Drawing(s) => s,
        _ => return Err(LevelActionError::NotDrawingPhase),
    };
    
    // Draw a random orb from the bag
    let orb_instance = match drawing_state.bag.draw_random() {
        Some(orb) => orb,
        None => return Err(LevelActionError::BagEmpty),
    };
    
    // Create draw context
    let context = create_draw_context(&drawing_state);
    
    // Calculate the effect of this orb
    let effect = crate::orb::effects::calculate_effect(
        &orb_instance.orb,
        &context,
        drawing_state.health,
    );
    
    // Build DrawResult from the effect
    let mut draw_result = DrawResult {
        orb_drawn: Some(orb_instance.clone()),
        ..Default::default()
    };
    
    let mut effects = Vec::new();
    
    match &effect {
        crate::orb::effects::OrbEffect::Damage { amount, is_lethal } => {
            draw_result.health_delta = -(*amount as i8);
            draw_result.is_lethal = *is_lethal;
            draw_result.bomb_consumed = true;
            drawing_state.bombs_consumed += 1;
            effects.push(LevelEffect::DamageTaken(*amount));
        }
        crate::orb::effects::OrbEffect::PointsEarned { final_points, .. } => {
            draw_result.points_delta = *final_points;
            effects.push(LevelEffect::PointsEarned(*final_points));
        }
        crate::orb::effects::OrbEffect::HealthRestored { actual_healed, .. } => {
            draw_result.health_delta = *actual_healed as i8;
            effects.push(LevelEffect::HealthRestored(*actual_healed));
        }
        crate::orb::effects::OrbEffect::MultiplierIncreased { increase, .. } => {
            draw_result.multiplier_delta = *increase;
            effects.push(LevelEffect::MultiplierIncreased(*increase));
        }
        crate::orb::effects::OrbEffect::ChipsEarned { amount } => {
            draw_result.chips_delta = *amount;
            effects.push(LevelEffect::ChipsEarned(*amount));
        }
        crate::orb::effects::OrbEffect::MoonRocksEarned { amount } => {
            draw_result.moon_rocks_delta = *amount;
            effects.push(LevelEffect::MoonRocksEarned(*amount));
        }
    }
    
    draw_result.effect_detail = Some(effect);
    effects.insert(0, LevelEffect::OrbDrawn(orb_instance.clone()));
    
    // Apply the draw result to get new values
    let applied = crate::orb::effects::apply_draw_result(
        &draw_result,
        drawing_state.points,
        drawing_state.health,
        drawing_state.multiplier,
        state.chips_earned_in_level,
        state.moon_rocks_earned_in_level,
    );
    
    // Update drawing state with new values
    drawing_state.points = applied.new_points;
    drawing_state.health = applied.new_health;
    drawing_state.multiplier = applied.new_multiplier;
    state.chips_earned_in_level = applied.new_chips;
    state.moon_rocks_earned_in_level = applied.new_moon_rocks;
    
    // Create draw record for history
    let record = DrawRecord {
        orb: orb_instance,
        points_after: drawing_state.points,
        health_after: drawing_state.health,
        multiplier_after: drawing_state.multiplier,
        orbs_remaining: drawing_state.bag.len(),
        chips_earned: draw_result.chips_delta,
        moon_rocks_earned: draw_result.moon_rocks_delta,
    };
    drawing_state.draw_history.push(record);
    
    // Update stats
    state.stats.record_draw(
        draw_result.points_delta,
        if draw_result.health_delta < 0 { (-draw_result.health_delta) as u32 } else { 0 },
        if draw_result.health_delta > 0 { draw_result.health_delta as u32 } else { 0 },
        draw_result.bomb_consumed,
    );
    state.stats.update_max_multiplier(drawing_state.multiplier.value());
    
    // Determine the next phase
    if applied.is_dead {
        // Player died
        let dead_state = DeadState {
            points_at_death: drawing_state.points,
            fatal_damage: if draw_result.health_delta < 0 { (-draw_result.health_delta) as u8 } else { 0 },
            fatal_orb: draw_result.orb_drawn.unwrap(),
            bombs_consumed: drawing_state.bombs_consumed,
            draw_history: drawing_state.draw_history,
        };
        state.phase = LevelPhase::Dead(dead_state);
        effects.push(LevelEffect::PlayerDied { 
            damage: if draw_result.health_delta < 0 { (-draw_result.health_delta) as u8 } else { 0 }
        });
    } else if drawing_state.milestone_reached() {
        // Milestone reached!
        effects.push(LevelEffect::MilestoneReached {
            points: drawing_state.points.value(),
            milestone: drawing_state.milestone,
        });
        state.phase = LevelPhase::MilestoneReached(MilestoneReachedState::from_drawing(drawing_state));
    } else if drawing_state.bag_empty() {
        // Bag depleted before milestone
        let points_short = drawing_state.milestone.saturating_sub(drawing_state.points.value());
        let depleted_state = BagDepletedState {
            final_points: drawing_state.points,
            final_health: drawing_state.health,
            milestone: drawing_state.milestone,
            points_short,
            draw_history: drawing_state.draw_history,
        };
        state.phase = LevelPhase::BagDepleted(depleted_state);
        effects.push(LevelEffect::BagDepleted {
            points: drawing_state.points.value(),
            needed: drawing_state.milestone,
        });
    } else {
        // Continue drawing
        state.phase = LevelPhase::Drawing(drawing_state);
    }
    
    Ok(LevelTransitionResult {
        new_state: state,
        effects,
    })
}

/// Process a cash out decision.
pub fn process_cash_out(state: LevelState) -> Result<LevelTransitionResult, LevelActionError> {
    // Must be at milestone
    let milestone_state = match &state.phase {
        LevelPhase::MilestoneReached(s) => s,
        _ => return Err(LevelActionError::NotAtMilestone),
    };
    
    let moon_rocks_earned = milestone_state.cash_out_value();
    let points = milestone_state.final_points;
    
    let effect = LevelEffect::CashedOut { moon_rocks: moon_rocks_earned };
    
    // Note: The actual state transition to "completed" would happen at the round level
    // because cash out ends the round. Here we just signal the intention.
    Ok(LevelTransitionResult::new(state).with_effect(effect))
}

/// Process a continue decision.
pub fn process_continue(state: LevelState) -> Result<LevelTransitionResult, LevelActionError> {
    // Must be at milestone
    let milestone_state = match &state.phase {
        LevelPhase::MilestoneReached(s) => s,
        _ => return Err(LevelActionError::CantContinue),
    };
    
    // Check if this is the final level
    if state.level_number.is_final() {
        return Err(LevelActionError::FinalLevel);
    }
    
    let glitch_chips_earned = milestone_state.continue_value();
    
    let effect = LevelEffect::Continued { glitch_chips: glitch_chips_earned };
    
    // Note: The actual transition to shopping/next level happens at the round level
    Ok(LevelTransitionResult::new(state).with_effect(effect))
}

// =============================================================================
// INTERNAL TRANSITION HELPERS
// =============================================================================

/// Transition from Drawing to the appropriate next phase after a draw.
/// Note: This function is no longer used - the logic is inlined in process_draw
fn transition_after_draw(
    _drawing_state: DrawingState,
    _draw_result: DrawResult,
    _level_number: LevelNumber,
    _stats: LevelStats,
    _chips_earned: GlitchChips,
    _moon_rocks_earned: MoonRocks,
) -> (LevelState, Vec<LevelEffect>) {
    // Logic is now inlined in process_draw for clarity
    unimplemented!("Logic inlined in process_draw")
}

/// Create a DrawRecord from a draw result
/// Note: This function is no longer used - the logic is inlined in process_draw
fn create_draw_record(
    _orb: OrbInstance,
    _drawing_state: &DrawingState,
    _draw_result: &DrawResult,
) -> DrawRecord {
    // Logic is now inlined in process_draw for clarity
    unimplemented!("Logic inlined in process_draw")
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
    let mut actions = Vec::new();
    
    match &state.phase {
        LevelPhase::Drawing(s) => {
            if !s.bag_empty() {
                actions.push(LevelAction::DrawOrb);
            }
        }
        LevelPhase::MilestoneReached(_) => {
            actions.push(LevelAction::CashOut);
            if !state.level_number.is_final() {
                actions.push(LevelAction::Continue);
            }
        }
        LevelPhase::Dead(_) | LevelPhase::BagDepleted(_) => {
            // No actions available - level has ended
        }
    }
    
    actions
}

/// Get a summary of the current level state for display
pub fn get_level_summary(state: &LevelState) -> LevelSummary {
    let (points, health, multiplier, orbs_remaining, bombs_consumed) = match &state.phase {
        LevelPhase::Drawing(s) => (
            s.points.value(),
            s.health.value(),
            s.multiplier.value(),
            s.bag.len(),
            s.bombs_consumed,
        ),
        LevelPhase::MilestoneReached(s) => (
            s.final_points.value(),
            s.final_health.value(),
            s.final_multiplier.value(),
            s.remaining_bag.len(),
            s.bombs_consumed,
        ),
        LevelPhase::Dead(s) => (
            s.points_at_death.value(),
            0,
            1.0,
            0,
            s.bombs_consumed,
        ),
        LevelPhase::BagDepleted(s) => (
            s.final_points.value(),
            s.final_health.value(),
            1.0,
            0,
            0,
        ),
    };
    
    let milestone = match &state.phase {
        LevelPhase::Drawing(s) => s.milestone,
        LevelPhase::MilestoneReached(s) => s.milestone,
        LevelPhase::Dead(_) => state.level_number.milestone(),
        LevelPhase::BagDepleted(s) => s.milestone,
    };
    
    LevelSummary {
        level_number: state.level_number.value(),
        points,
        milestone,
        health,
        max_health: crate::config::MAX_HEALTH,
        multiplier,
        orbs_remaining,
        bombs_consumed,
        phase_name: match &state.phase {
            LevelPhase::Drawing(_) => "Drawing",
            LevelPhase::MilestoneReached(_) => "Milestone Reached",
            LevelPhase::Dead(_) => "Dead",
            LevelPhase::BagDepleted(_) => "Bag Depleted",
        },
        is_in_progress: state.phase.is_in_progress(),
    }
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
