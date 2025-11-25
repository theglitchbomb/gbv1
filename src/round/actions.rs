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
    // Check if round has ended
    if state.phase.is_ended() {
        return Err(RoundActionError::RoundEnded);
    }
    
    match (action, &state.phase) {
        // StartRound is only valid in AwaitingStart
        (RoundAction::StartRound, RoundPhase::AwaitingStart(s)) => {
            if moon_rocks.can_afford(s.entry_cost) {
                Ok(())
            } else {
                Err(RoundActionError::InsufficientFundsToStart {
                    cost: s.entry_cost,
                    available: moon_rocks.value(),
                })
            }
        }
        (RoundAction::StartRound, _) => Err(RoundActionError::NotAwaitingStart),
        
        // LevelAction is only valid in PlayingLevel
        (RoundAction::LevelAction(_), RoundPhase::PlayingLevel(_)) => Ok(()),
        (RoundAction::LevelAction(_), _) => Err(RoundActionError::NotPlayingLevel),
        
        // ShopPurchase and ExitShop are only valid in Shopping
        (RoundAction::ShopPurchase(_), RoundPhase::Shopping(_)) => Ok(()),
        (RoundAction::ShopPurchase(_), _) => Err(RoundActionError::NotShopping),
        
        (RoundAction::ExitShop, RoundPhase::Shopping(s)) => {
            if moon_rocks.can_afford(s.next_level_cost) {
                Ok(())
            } else {
                Err(RoundActionError::CannotAffordNextLevel {
                    cost: s.next_level_cost,
                    available: moon_rocks.value(),
                })
            }
        }
        (RoundAction::ExitShop, _) => Err(RoundActionError::NotShopping),
    }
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
    // Validate the action first
    validate_action(&state, &action, moon_rocks)?;
    
    // Dispatch based on action type
    match action {
        RoundAction::StartRound => process_start_round(state, moon_rocks),
        RoundAction::LevelAction(level_action) => process_level_action(state, level_action),
        RoundAction::ShopPurchase(item_id) => process_shop_purchase(state, item_id),
        RoundAction::ExitShop => process_exit_shop(state, moon_rocks),
    }
}

/// Start the round (transition from AwaitingStart to PlayingLevel)
pub fn process_start_round(
    mut state: RoundState,
    moon_rocks: MoonRocks,
) -> Result<RoundTransitionResult, RoundActionError> {
    let awaiting = match &state.phase {
        RoundPhase::AwaitingStart(s) => s,
        _ => return Err(RoundActionError::NotAwaitingStart),
    };
    
    let entry_cost = awaiting.entry_cost;
    
    if !moon_rocks.can_afford(entry_cost) {
        return Err(RoundActionError::InsufficientFundsToStart {
            cost: entry_cost,
            available: moon_rocks.value(),
        });
    }
    
    // Create initial level state
    let bag = crate::orb::OrbBag::starting_bag();
    let level_state = crate::level::LevelState::new(LevelNumber::one(), bag);
    
    // Transition to PlayingLevel
    let mut playing_state = PlayingLevelState::new(level_state);
    playing_state.costs_paid = entry_cost;
    
    state.phase = RoundPhase::PlayingLevel(playing_state);
    
    let mut result = RoundTransitionResult::new(state);
    result.moon_rocks_delta = -(entry_cost as i32);
    result.effects.push(RoundEffect::RoundStarted { cost: entry_cost });
    result.effects.push(RoundEffect::LevelStarted {
        level: LevelNumber::one(),
        cost: entry_cost,
    });
    
    Ok(result)
}

/// Process a level action (delegates to level state machine)
pub fn process_level_action(
    mut state: RoundState,
    action: LevelAction,
) -> Result<RoundTransitionResult, RoundActionError> {
    let mut playing_state = match &state.phase {
        RoundPhase::PlayingLevel(s) => s.clone(),
        _ => return Err(RoundActionError::NotPlayingLevel),
    };
    
    // Delegate to level state machine
    let level_result = crate::level::apply_action(playing_state.level_state, action)
        .map_err(RoundActionError::LevelError)?;
    
    playing_state.level_state = level_result.new_state;
    
    // Process level effects and determine if round state changes
    let mut effects: Vec<RoundEffect> = level_result
        .effects
        .iter()
        .map(|e| RoundEffect::LevelEffect(e.clone()))
        .collect();
    
    let mut moon_rocks_delta = 0i32;
    
    // Check for level completion effects
    for effect in &level_result.effects {
        match effect {
            crate::level::LevelEffect::CashedOut { moon_rocks } => {
                // Player cashed out - end round
                let level = playing_state.level_state.level_number;
                let points = playing_state.level_state.phase.current_points().value();
                
                let completed_state = RoundCompletedState {
                    cash_out_level: level,
                    points_cashed_out: points,
                    moon_rocks_from_cash_out: *moon_rocks,
                    moon_rocks_from_orbs: playing_state.moon_rocks_from_orbs,
                    total_moon_rocks_earned: MoonRocks::new(moon_rocks.value() + playing_state.moon_rocks_from_orbs.value()),
                    costs_paid: playing_state.costs_paid,
                    net_moon_rocks: RoundCompletedState::calculate_net(
                        *moon_rocks,
                        playing_state.moon_rocks_from_orbs,
                        playing_state.costs_paid,
                    ),
                    level_stats: vec![playing_state.level_state.stats.clone()],
                    best_level_points: points,
                };
                
                moon_rocks_delta = moon_rocks.value() as i32;
                
                state.phase = RoundPhase::Completed(completed_state);
                effects.push(RoundEffect::CashedOut {
                    level,
                    moon_rocks: *moon_rocks,
                });
                
                return Ok(RoundTransitionResult {
                    new_state: state,
                    effects,
                    moon_rocks_delta,
                });
            }
            crate::level::LevelEffect::Continued { glitch_chips } => {
                // Player continues - enter shopping phase
                let level = playing_state.level_state.level_number;
                let points = playing_state.level_state.phase.current_points().value();
                
                // Add chips from points conversion to round chips
                playing_state.round_chips = GlitchChips::new(
                    playing_state.round_chips.value() + glitch_chips.value()
                );
                
                // Record level stats
                state.stats.record_level(level, points, &playing_state.level_state.stats);
                state.level_history.push(crate::level::LevelOutcome::Continued {
                    points: crate::currency::Points::new(points),
                    glitch_chips_earned: *glitch_chips,
                });
                
                // Transition to shopping
                if let Some(shopping_state) = ShoppingState::new(
                    state.shop_state.clone(),
                    playing_state.round_chips,
                    level,
                    playing_state.moon_rocks_from_orbs,
                    playing_state.costs_paid,
                ) {
                    state.phase = RoundPhase::Shopping(shopping_state);
                    effects.push(RoundEffect::ShopEntered {
                        chips_available: playing_state.round_chips,
                    });
                }
                
                return Ok(RoundTransitionResult {
                    new_state: state,
                    effects,
                    moon_rocks_delta,
                });
            }
            crate::level::LevelEffect::PlayerDied { damage } => {
                // Player died - round lost
                let level = playing_state.level_state.level_number;
                let points = playing_state.level_state.phase.current_points().value();
                
                let lost_state = RoundLostState {
                    reason: RoundLossReason::Death { fatal_damage: *damage },
                    loss_level: level,
                    points_lost: points,
                    costs_paid: playing_state.costs_paid,
                    moon_rocks_from_orbs: playing_state.moon_rocks_from_orbs,
                    net_moon_rocks: playing_state.moon_rocks_from_orbs.value() as i32 - playing_state.costs_paid as i32,
                    level_stats: vec![playing_state.level_state.stats.clone()],
                };
                
                state.phase = RoundPhase::Lost(lost_state);
                effects.push(RoundEffect::RoundLost {
                    level,
                    reason: RoundLossReason::Death { fatal_damage: *damage },
                });
                
                return Ok(RoundTransitionResult {
                    new_state: state,
                    effects,
                    moon_rocks_delta,
                });
            }
            crate::level::LevelEffect::BagDepleted { points, needed } => {
                // Bag depleted - round lost
                let level = playing_state.level_state.level_number;
                let points_short = needed.saturating_sub(*points);
                
                let lost_state = RoundLostState {
                    reason: RoundLossReason::BagDepleted { points_short },
                    loss_level: level,
                    points_lost: *points,
                    costs_paid: playing_state.costs_paid,
                    moon_rocks_from_orbs: playing_state.moon_rocks_from_orbs,
                    net_moon_rocks: playing_state.moon_rocks_from_orbs.value() as i32 - playing_state.costs_paid as i32,
                    level_stats: vec![playing_state.level_state.stats.clone()],
                };
                
                state.phase = RoundPhase::Lost(lost_state);
                effects.push(RoundEffect::RoundLost {
                    level,
                    reason: RoundLossReason::BagDepleted { points_short },
                });
                
                return Ok(RoundTransitionResult {
                    new_state: state,
                    effects,
                    moon_rocks_delta,
                });
            }
            crate::level::LevelEffect::MoonRocksEarned(amount) => {
                // Direct moon rocks from orb
                playing_state.moon_rocks_from_orbs = MoonRocks::new(
                    playing_state.moon_rocks_from_orbs.value() + amount
                );
                moon_rocks_delta += *amount as i32;
            }
            crate::level::LevelEffect::ChipsEarned(amount) => {
                // Direct chips from orb
                playing_state.round_chips = GlitchChips::new(
                    playing_state.round_chips.value() + amount
                );
            }
            _ => {}
        }
    }
    
    // No state change - level continues
    state.phase = RoundPhase::PlayingLevel(playing_state);
    
    Ok(RoundTransitionResult {
        new_state: state,
        effects,
        moon_rocks_delta,
    })
}

/// Process a shop purchase
pub fn process_shop_purchase(
    mut state: RoundState,
    item_id: ShopItemId,
) -> Result<RoundTransitionResult, RoundActionError> {
    let mut shopping_state = match state.phase {
        RoundPhase::Shopping(s) => s,
        _ => return Err(RoundActionError::NotShopping),
    };
    
    // Attempt the purchase
    let purchase_result = crate::shop::attempt_purchase(
        &mut shopping_state.shop,
        item_id,
        shopping_state.available_chips,
    );
    
    match purchase_result {
        crate::shop::PurchaseResult::Success {
            item_id,
            price_paid,
            remaining_chips,
            orb_received,
        } => {
            // Update chips
            shopping_state.available_chips = remaining_chips;
            
            // Add orb to purchased orbs
            state.purchased_orbs.add(orb_received.clone());
            
            // Record purchase in stats
            state.stats.record_purchase();
            
            // Update shop state in round state
            state.shop_state = shopping_state.shop.clone();
            
            state.phase = RoundPhase::Shopping(shopping_state);
            
            let mut result = RoundTransitionResult::new(state);
            result.effects.push(RoundEffect::ItemPurchased {
                item_id,
                cost: price_paid,
                orb: orb_received,
            });
            
            Ok(result)
        }
        crate::shop::PurchaseResult::InsufficientFunds { price, available } => {
            Err(RoundActionError::InsufficientChips {
                cost: price,
                available: available.value(),
            })
        }
        crate::shop::PurchaseResult::ItemNotFound(id) => {
            Err(RoundActionError::ShopItemNotFound(id))
        }
    }
}

/// Process exiting the shop
pub fn process_exit_shop(
    mut state: RoundState,
    moon_rocks: MoonRocks,
) -> Result<RoundTransitionResult, RoundActionError> {
    let shopping_state = match &state.phase {
        RoundPhase::Shopping(s) => s.clone(),
        _ => return Err(RoundActionError::NotShopping),
    };
    
    let next_level_cost = shopping_state.next_level_cost;
    
    if !moon_rocks.can_afford(next_level_cost) {
        return Err(RoundActionError::CannotAffordNextLevel {
            cost: next_level_cost,
            available: moon_rocks.value(),
        });
    }
    
    // Build bag with purchases
    let bag = state.purchased_orbs.build_bag();
    
    // Create new level state
    let level_state = crate::level::LevelState::new(shopping_state.next_level, bag);
    
    // Transition to PlayingLevel
    let mut playing_state = PlayingLevelState::new(level_state);
    playing_state.round_chips = shopping_state.available_chips;
    playing_state.moon_rocks_from_orbs = shopping_state.moon_rocks_from_orbs;
    playing_state.costs_paid = shopping_state.costs_paid + next_level_cost;
    
    state.phase = RoundPhase::PlayingLevel(playing_state);
    
    let mut result = RoundTransitionResult::new(state);
    result.moon_rocks_delta = -(next_level_cost as i32);
    result.effects.push(RoundEffect::ShopExited {
        level_cost_paid: next_level_cost,
    });
    result.effects.push(RoundEffect::LevelStarted {
        level: shopping_state.next_level,
        cost: next_level_cost,
    });
    
    Ok(result)
}

// =============================================================================
// INTERNAL TRANSITION HELPERS
// =============================================================================

/// Handle level completion - transition to appropriate next state
/// Note: This logic is now inlined in process_level_action
fn handle_level_completion(
    _state: RoundState,
    _level_result: LevelTransitionResult,
    _moon_rocks: MoonRocks,
) -> RoundTransitionResult {
    unimplemented!("Logic inlined in process_level_action")
}

/// Transition from PlayingLevel to Shopping
/// Note: This logic is now inlined in process_level_action
fn transition_to_shopping(
    _state: RoundState,
    _glitch_chips: GlitchChips,
) -> RoundTransitionResult {
    unimplemented!("Logic inlined in process_level_action")
}

/// Transition from Shopping to PlayingLevel (next level)
/// Note: This logic is now inlined in process_exit_shop
fn transition_to_next_level(
    _state: RoundState,
    _moon_rocks: MoonRocks,
) -> RoundTransitionResult {
    unimplemented!("Logic inlined in process_exit_shop")
}

/// Transition to round completed (cash out)
/// Note: This logic is now inlined in process_level_action
fn transition_to_completed(
    _state: RoundState,
    _cash_out_level: LevelNumber,
    _points: u32,
) -> RoundTransitionResult {
    unimplemented!("Logic inlined in process_level_action")
}

/// Transition to round lost
/// Note: This logic is now inlined in process_level_action
fn transition_to_lost(
    _state: RoundState,
    _level: LevelNumber,
    _reason: RoundLossReason,
    _points_lost: u32,
) -> RoundTransitionResult {
    unimplemented!("Logic inlined in process_level_action")
}

/// Transition to forced cash out
/// Note: This would be called when player can't afford next level
fn transition_to_forced_cash_out(
    _state: RoundState,
    _level: LevelNumber,
    _points: u32,
    _unaffordable_cost: u32,
) -> RoundTransitionResult {
    unimplemented!("Logic not yet needed")
}

// =============================================================================
// STATE QUERY FUNCTIONS
// =============================================================================

/// Get available actions for the current state
pub fn available_actions(state: &RoundState, moon_rocks: MoonRocks) -> Vec<RoundAction> {
    let mut actions = Vec::new();
    
    match &state.phase {
        RoundPhase::AwaitingStart(s) => {
            if moon_rocks.can_afford(s.entry_cost) {
                actions.push(RoundAction::StartRound);
            }
        }
        RoundPhase::PlayingLevel(s) => {
            // Get level actions and wrap them
            let level_actions = crate::level::available_actions(&s.level_state);
            for action in level_actions {
                actions.push(RoundAction::LevelAction(action));
            }
        }
        RoundPhase::Shopping(s) => {
            // Can always purchase if items available and affordable
            for item in crate::shop::get_affordable_items(&state.shop_state, s.available_chips) {
                actions.push(RoundAction::ShopPurchase(item.item.id));
            }
            // Can exit shop if can afford next level
            if moon_rocks.can_afford(s.next_level_cost) {
                actions.push(RoundAction::ExitShop);
            }
        }
        _ => {
            // Round has ended, no actions available
        }
    }
    
    actions
}

/// Get a summary of the current round state for display
pub fn get_round_summary(state: &RoundState, _moon_rocks: MoonRocks) -> RoundSummary {
    let (current_level, glitch_chips, moon_rocks_earned, costs_paid) = match &state.phase {
        RoundPhase::AwaitingStart(_) => (None, 0, 0, 0),
        RoundPhase::PlayingLevel(s) => (
            Some(s.level_state.level_number.value()),
            s.round_chips.value(),
            s.moon_rocks_from_orbs.value(),
            s.costs_paid,
        ),
        RoundPhase::Shopping(s) => (
            Some(s.level_completed.value()),
            s.available_chips.value(),
            s.moon_rocks_from_orbs.value(),
            s.costs_paid,
        ),
        RoundPhase::Completed(s) => (
            Some(s.cash_out_level.value()),
            0,
            s.total_moon_rocks_earned.value(),
            s.costs_paid,
        ),
        RoundPhase::Lost(s) => (
            Some(s.loss_level.value()),
            0,
            s.moon_rocks_from_orbs.value(),
            s.costs_paid,
        ),
        RoundPhase::ForcedCashOut(s) => (
            Some(s.cash_out_level.value()),
            0,
            s.total_moon_rocks_earned.value(),
            s.costs_paid,
        ),
    };
    
    RoundSummary {
        round_number: state.round_number.value(),
        phase_name: state.phase.phase_name(),
        current_level,
        glitch_chips,
        moon_rocks_earned,
        costs_paid,
        levels_completed: state.level_history.len() as u8,
        is_in_progress: state.phase.is_in_progress(),
    }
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
    let next_level = current_level.next();
    let next_level_cost = next_level.map(|l| l.entry_cost()).unwrap_or(0);
    let available = moon_rocks.value();
    let can_afford = available >= next_level_cost;
    let shortfall = if can_afford { 0 } else { next_level_cost - available };
    
    ContinueAffordability {
        can_afford,
        next_level_cost,
        available_moon_rocks: available,
        shortfall,
    }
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
