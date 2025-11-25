//! Game actions and state transitions.
//!
//! This module defines the actions that can be taken during a game
//! and the pure transition functions that produce new states.

use crate::currency::MoonRocks;
use crate::round::{RoundAction, RoundNumber, RoundState, RoundTransitionResult};

use super::state::*;

// =============================================================================
// GAME ACTIONS - Commands that trigger state transitions
// =============================================================================

/// Actions that can be taken during a game.
/// These compose round actions and add game-specific actions.
#[derive(Debug, Clone, PartialEq)]
pub enum GameAction {
    /// Start the game (begin Round 1)
    StartGame,

    /// Perform a round action (delegates to round state machine)
    RoundAction(RoundAction),

    /// Start the next round (after one ends)
    StartNextRound,

    /// Quit the game early (forfeit)
    Quit,
}

// =============================================================================
// ACTION VALIDATION
// =============================================================================

/// Error when an action cannot be performed in the current state
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameActionError {
    /// Cannot start - game already started
    GameAlreadyStarted,
    /// Cannot start - game has ended
    GameEnded,
    /// Cannot perform round action - not in a round
    NotInRound,
    /// Round action error (delegated)
    RoundError(crate::round::RoundActionError),
    /// Cannot start next round - still in current round
    RoundStillInProgress,
    /// Cannot start next round - game has ended
    NoMoreRounds,
    /// Cannot start next round - insufficient funds
    InsufficientFundsForRound { cost: u32, available: u32 },
    /// Cannot quit - game already ended
    CannotQuit,
}

impl From<crate::round::RoundActionError> for GameActionError {
    fn from(err: crate::round::RoundActionError) -> Self {
        GameActionError::RoundError(err)
    }
}

/// Check if an action is valid for the current game phase
pub fn validate_action(state: &GameState, action: &GameAction) -> Result<(), GameActionError> {
    // Check if game has ended
    if state.phase.is_ended() {
        return match action {
            GameAction::Quit => Err(GameActionError::CannotQuit),
            _ => Err(GameActionError::GameEnded),
        };
    }
    
    match (action, &state.phase) {
        // StartGame is only valid in Ready phase
        (GameAction::StartGame, GamePhase::Ready) => Ok(()),
        (GameAction::StartGame, _) => Err(GameActionError::GameAlreadyStarted),
        
        // RoundAction is only valid in RoundInProgress
        (GameAction::RoundAction(_), GamePhase::RoundInProgress(_)) => Ok(()),
        (GameAction::RoundAction(_), _) => Err(GameActionError::NotInRound),
        
        // StartNextRound is only valid in BetweenRounds
        (GameAction::StartNextRound, GamePhase::BetweenRounds(s)) => {
            let cost = crate::config::level_entry_cost(1);
            if state.moon_rocks.can_afford(cost) {
                Ok(())
            } else {
                Err(GameActionError::InsufficientFundsForRound {
                    cost,
                    available: state.moon_rocks.value(),
                })
            }
        }
        (GameAction::StartNextRound, GamePhase::RoundInProgress(_)) => {
            Err(GameActionError::RoundStillInProgress)
        }
        (GameAction::StartNextRound, _) => Err(GameActionError::NoMoreRounds),
        
        // Quit is valid when game is in progress
        (GameAction::Quit, _) if state.phase.is_in_progress() => Ok(()),
        (GameAction::Quit, _) => Err(GameActionError::CannotQuit),
    }
}

/// Check if the game can be started
pub fn can_start_game(state: &GameState) -> bool {
    matches!(state.phase, GamePhase::Ready)
}

/// Check if a round action can be performed
pub fn can_do_round_action(state: &GameState) -> bool {
    matches!(state.phase, GamePhase::RoundInProgress(_))
}

/// Check if next round can be started
pub fn can_start_next_round(state: &GameState) -> bool {
    match &state.phase {
        GamePhase::BetweenRounds(s) => {
            let cost = crate::config::level_entry_cost(1);
            state.moon_rocks.can_afford(cost)
        }
        _ => false,
    }
}

/// Check if the game can be quit
pub fn can_quit(state: &GameState) -> bool {
    state.phase.is_in_progress()
}

// =============================================================================
// STATE TRANSITION RESULT
// =============================================================================

/// Result of a game state transition.
/// Contains the new state and any side effects.
#[derive(Debug, Clone)]
pub struct GameTransitionResult {
    /// The new game state
    pub new_state: GameState,
    /// Side effects from the transition
    pub effects: Vec<GameEffect>,
}

impl GameTransitionResult {
    /// Create a new transition result
    pub fn new(new_state: GameState) -> Self {
        Self {
            new_state,
            effects: Vec::new(),
        }
    }

    /// Add an effect
    pub fn with_effect(mut self, effect: GameEffect) -> Self {
        self.effects.push(effect);
        self
    }
}

// =============================================================================
// GAME EFFECTS - Side effects from transitions
// =============================================================================

/// Side effects from game transitions.
/// Used for UI updates, persistence, etc.
#[derive(Debug, Clone, PartialEq)]
pub enum GameEffect {
    /// Game was started
    GameStarted { game_id: GameId },

    /// Round was started
    RoundStarted { round: RoundNumber },

    /// Round was completed
    RoundCompleted {
        round: RoundNumber,
        outcome: crate::round::RoundOutcome,
        new_moon_rocks: MoonRocks,
    },

    /// Game was completed (all rounds played)
    GameCompleted {
        final_score: MoonRocks,
        is_leaderboard_eligible: bool,
    },

    /// Player went bankrupt
    PlayerBankrupt { round: RoundNumber },

    /// Player quit
    PlayerQuit { round: RoundNumber },

    /// Moon Rocks changed
    MoonRocksChanged {
        old_value: MoonRocks,
        new_value: MoonRocks,
        delta: i32,
    },

    /// Delegated round effect
    RoundEffect(crate::round::RoundEffect),
}

// =============================================================================
// CORE TRANSITION FUNCTIONS
// =============================================================================

/// Apply an action to a game state, producing a new state and effects.
///
/// This is the main entry point for the game state machine.
pub fn apply_action(
    state: GameState,
    action: GameAction,
) -> Result<GameTransitionResult, GameActionError> {
    // Validate the action first
    validate_action(&state, &action)?;
    
    // Dispatch based on action type
    match action {
        GameAction::StartGame => process_start_game(state),
        GameAction::RoundAction(round_action) => process_round_action(state, round_action),
        GameAction::StartNextRound => process_start_next_round(state),
        GameAction::Quit => process_quit(state),
    }
}

/// Start the game (transition from Ready to RoundInProgress)
pub fn process_start_game(mut state: GameState) -> Result<GameTransitionResult, GameActionError> {
    // Must be in Ready phase
    if !matches!(state.phase, GamePhase::Ready) {
        return Err(GameActionError::GameAlreadyStarted);
    }
    
    // Record start time
    use std::time::{SystemTime, UNIX_EPOCH};
    state.started_at = Some(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    );
    
    // Create round 1 state
    let round_state = crate::round::init_round_one(state.moon_rocks);
    state.phase = GamePhase::RoundInProgress(RoundInProgressState::new(round_state));
    
    let mut result = GameTransitionResult::new(state);
    result.effects.push(GameEffect::GameStarted { game_id: result.new_state.game_id });
    result.effects.push(GameEffect::RoundStarted { round: RoundNumber::one() });
    
    Ok(result)
}

/// Process a round action (delegates to round state machine)
pub fn process_round_action(
    mut state: GameState,
    action: RoundAction,
) -> Result<GameTransitionResult, GameActionError> {
    let round_in_progress = match &state.phase {
        GamePhase::RoundInProgress(s) => s.clone(),
        _ => return Err(GameActionError::NotInRound),
    };
    
    // Delegate to round state machine
    let round_result = crate::round::apply_action(
        round_in_progress.round_state,
        action,
        state.moon_rocks,
    ).map_err(GameActionError::RoundError)?;
    
    // Apply moon rocks delta
    let old_moon_rocks = state.moon_rocks;
    if round_result.moon_rocks_delta > 0 {
        state.moon_rocks = state.moon_rocks.saturating_add(round_result.moon_rocks_delta as u32);
    } else if round_result.moon_rocks_delta < 0 {
        state.moon_rocks = state.moon_rocks.saturating_sub((-round_result.moon_rocks_delta) as u32);
    }
    
    // Wrap round effects in game effects
    let mut effects: Vec<GameEffect> = round_result
        .effects
        .iter()
        .map(|e| GameEffect::RoundEffect(e.clone()))
        .collect();
    
    // Add moon rocks change effect if changed
    if state.moon_rocks != old_moon_rocks {
        effects.push(GameEffect::MoonRocksChanged {
            old_value: old_moon_rocks,
            new_value: state.moon_rocks,
            delta: round_result.moon_rocks_delta,
        });
    }
    
    // Check if round ended
    if round_result.new_state.phase.is_ended() {
        let round_outcome = round_result.new_state.outcome();
        let round_number = round_result.new_state.round_number;
        
        if let Some(outcome) = round_outcome {
            // Record round stats
            state.stats.record_round(&round_result.new_state.stats, &outcome);
            state.round_history.push(outcome.clone());
            state.round_stats_history.push(round_result.new_state.stats.clone());
            
            effects.push(GameEffect::RoundCompleted {
                round: round_number,
                outcome: outcome.clone(),
                new_moon_rocks: state.moon_rocks,
            });
            
            // Check if game should end
            if round_number.is_final() {
                // Game over - all 5 rounds completed
                state.stats.finalize(state.moon_rocks);
                
                let game_over_state = GameOverState {
                    final_score: state.moon_rocks,
                    game_stats: state.stats.clone(),
                    round_outcomes: state.round_history.clone(),
                    round_stats: state.round_stats_history.clone(),
                };
                state.phase = GamePhase::GameOver(game_over_state);
                
                effects.push(GameEffect::GameCompleted {
                    final_score: state.moon_rocks,
                    is_leaderboard_eligible: true,
                });
            } else if state.moon_rocks.value() < crate::config::level_entry_cost(1) {
                // Player is bankrupt
                state.stats.finalize(state.moon_rocks);
                
                let bankrupt_state = BankruptState {
                    bankrupt_round: round_number.next().unwrap_or(round_number),
                    final_moon_rocks: state.moon_rocks,
                    game_stats: state.stats.clone(),
                    round_outcomes: state.round_history.clone(),
                };
                state.phase = GamePhase::Bankrupt(bankrupt_state);
                
                effects.push(GameEffect::PlayerBankrupt { round: round_number });
            } else {
                // Transition to between rounds
                if let Some(between_state) = BetweenRoundsState::new(
                    round_number,
                    outcome,
                    state.moon_rocks,
                ) {
                    state.phase = GamePhase::BetweenRounds(between_state);
                }
            }
        }
    } else {
        // Round still in progress
        state.phase = GamePhase::RoundInProgress(RoundInProgressState::new(round_result.new_state));
    }
    
    Ok(GameTransitionResult {
        new_state: state,
        effects,
    })
}

/// Start the next round
pub fn process_start_next_round(mut state: GameState) -> Result<GameTransitionResult, GameActionError> {
    let between = match &state.phase {
        GamePhase::BetweenRounds(s) => s,
        GamePhase::RoundInProgress(_) => return Err(GameActionError::RoundStillInProgress),
        _ => return Err(GameActionError::NoMoreRounds),
    };
    
    let next_round = between.next_round;
    let cost = crate::config::level_entry_cost(1);
    
    if !state.moon_rocks.can_afford(cost) {
        return Err(GameActionError::InsufficientFundsForRound {
            cost,
            available: state.moon_rocks.value(),
        });
    }
    
    // Create new round state
    let round_state = crate::round::init_round(next_round, state.moon_rocks);
    state.phase = GamePhase::RoundInProgress(RoundInProgressState::new(round_state));
    
    let mut result = GameTransitionResult::new(state);
    result.effects.push(GameEffect::RoundStarted { round: next_round });
    
    Ok(result)
}

/// Process quitting the game
pub fn process_quit(mut state: GameState) -> Result<GameTransitionResult, GameActionError> {
    if !state.phase.is_in_progress() {
        return Err(GameActionError::CannotQuit);
    }
    
    let current_round = state.current_round().unwrap_or(RoundNumber::one());
    
    // Game ends without eligibility for leaderboard
    state.stats.finalize(state.moon_rocks);
    
    let bankrupt_state = BankruptState {
        bankrupt_round: current_round,
        final_moon_rocks: state.moon_rocks,
        game_stats: state.stats.clone(),
        round_outcomes: state.round_history.clone(),
    };
    state.phase = GamePhase::Bankrupt(bankrupt_state);
    
    let mut result = GameTransitionResult::new(state);
    result.effects.push(GameEffect::PlayerQuit { round: current_round });
    
    Ok(result)
}

// =============================================================================
// INTERNAL TRANSITION HELPERS
// =============================================================================

/// Handle round completion - transition to appropriate next state
/// Note: This logic is now inlined in process_round_action
fn handle_round_completion(
    _state: GameState,
    _round_result: RoundTransitionResult,
) -> GameTransitionResult {
    unimplemented!("Logic inlined in process_round_action")
}

/// Transition to next round
/// Note: This logic is now inlined in process_start_next_round
fn transition_to_next_round(_state: GameState) -> GameTransitionResult {
    unimplemented!("Logic inlined in process_start_next_round")
}

/// Transition to game over (all rounds completed)
/// Note: This logic is now inlined in process_round_action
fn transition_to_game_over(_state: GameState) -> GameTransitionResult {
    unimplemented!("Logic inlined in process_round_action")
}

/// Transition to bankrupt
/// Note: This logic is now inlined in process_round_action
fn transition_to_bankrupt(_state: GameState, _round: RoundNumber) -> GameTransitionResult {
    unimplemented!("Logic inlined in process_round_action")
}

/// Check if player is bankrupt (cannot afford to start a round)
fn check_bankruptcy(moon_rocks: MoonRocks) -> bool {
    let round_start_cost = crate::config::level_entry_cost(1);
    !moon_rocks.can_afford(round_start_cost)
}

// =============================================================================
// STATE QUERY FUNCTIONS
// =============================================================================

/// Get available actions for the current state
pub fn available_actions(state: &GameState) -> Vec<GameAction> {
    let mut actions = Vec::new();
    
    match &state.phase {
        GamePhase::Ready => {
            actions.push(GameAction::StartGame);
        }
        GamePhase::RoundInProgress(s) => {
            // Get round actions and wrap them
            let round_actions = crate::round::available_actions(&s.round_state, state.moon_rocks);
            for action in round_actions {
                actions.push(GameAction::RoundAction(action));
            }
            actions.push(GameAction::Quit);
        }
        GamePhase::BetweenRounds(_) => {
            if can_start_next_round(state) {
                actions.push(GameAction::StartNextRound);
            }
            actions.push(GameAction::Quit);
        }
        _ => {
            // Game has ended, no actions available
        }
    }
    
    actions
}

/// Get the full summary of the game state
pub fn get_full_summary(state: &GameState) -> FullGameSummary {
    let game_summary = get_game_summary(state);
    
    let (round_summary, level_summary) = match &state.phase {
        GamePhase::RoundInProgress(s) => {
            let round_summary = crate::round::get_round_summary(&s.round_state, state.moon_rocks);
            let level_summary = match &s.round_state.phase {
                crate::round::RoundPhase::PlayingLevel(ps) => {
                    Some(crate::level::get_level_summary(&ps.level_state))
                }
                _ => None,
            };
            (Some(round_summary), level_summary)
        }
        _ => (None, None),
    };
    
    FullGameSummary {
        game_summary,
        round_summary,
        level_summary,
    }
}

/// Full summary including nested state details
#[derive(Debug, Clone)]
pub struct FullGameSummary {
    pub game_summary: GameSummary,
    pub round_summary: Option<crate::round::RoundSummary>,
    pub level_summary: Option<crate::level::LevelSummary>,
}

// =============================================================================
// GAME INITIALIZATION
// =============================================================================

/// Initialize a new game
pub fn init_game() -> GameState {
    GameState::new()
}

/// Initialize a new game with a specific game ID
pub fn init_game_with_id(game_id: GameId) -> GameState {
    let mut state = GameState::new();
    state.game_id = game_id;
    state
}

/// Initialize a new game with a custom starting amount (for testing/variants)
pub fn init_game_with_starting_rocks(starting: MoonRocks) -> GameState {
    let mut state = GameState::new();
    state.moon_rocks = starting;
    state.stats = GameStats::new(starting.value());
    state
}

// =============================================================================
// SERIALIZATION HELPERS
// =============================================================================

/// Snapshot of game state for persistence
#[derive(Debug, Clone)]
pub struct GameSnapshot {
    pub game_id: GameId,
    pub moon_rocks: u32,
    pub current_round: u8,
    pub rounds_completed: u8,
    pub stats: GameStats,
    pub is_complete: bool,
    pub is_leaderboard_eligible: bool,
}

/// Create a snapshot from game state
pub fn create_snapshot(state: &GameState) -> GameSnapshot {
    GameSnapshot {
        game_id: state.game_id,
        moon_rocks: state.moon_rocks.value(),
        current_round: state.current_round().map(|r| r.value()).unwrap_or(0),
        rounds_completed: state.stats.rounds_completed,
        stats: state.stats.clone(),
        is_complete: state.is_complete(),
        is_leaderboard_eligible: state.is_leaderboard_eligible(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_action_variants() {
        let actions = [
            GameAction::StartGame,
            GameAction::RoundAction(RoundAction::StartRound),
            GameAction::StartNextRound,
            GameAction::Quit,
        ];
        assert_eq!(actions.len(), 4);
    }

    #[test]
    fn test_init_game() {
        let state = init_game();
        assert!(matches!(state.phase, GamePhase::Ready));
        assert_eq!(state.moon_rocks.value(), crate::config::STARTING_MOON_ROCKS);
    }
}
