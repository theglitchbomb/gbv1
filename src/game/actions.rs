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
    todo!("Implement action validation")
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
    todo!("Implement main action dispatcher")
}

/// Start the game (transition from Ready to RoundInProgress)
pub fn process_start_game(state: GameState) -> Result<GameTransitionResult, GameActionError> {
    todo!("Implement game start")
}

/// Process a round action (delegates to round state machine)
pub fn process_round_action(
    state: GameState,
    action: RoundAction,
) -> Result<GameTransitionResult, GameActionError> {
    todo!("Implement round action delegation")
}

/// Start the next round
pub fn process_start_next_round(state: GameState) -> Result<GameTransitionResult, GameActionError> {
    todo!("Implement next round start")
}

/// Process quitting the game
pub fn process_quit(state: GameState) -> Result<GameTransitionResult, GameActionError> {
    todo!("Implement quit processing")
}

// =============================================================================
// INTERNAL TRANSITION HELPERS
// =============================================================================

/// Handle round completion - transition to appropriate next state
fn handle_round_completion(
    state: GameState,
    round_result: RoundTransitionResult,
) -> GameTransitionResult {
    todo!("Implement round completion handling")
}

/// Transition to next round
fn transition_to_next_round(state: GameState) -> GameTransitionResult {
    todo!("Implement transition to next round")
}

/// Transition to game over (all rounds completed)
fn transition_to_game_over(state: GameState) -> GameTransitionResult {
    todo!("Implement transition to game over")
}

/// Transition to bankrupt
fn transition_to_bankrupt(state: GameState, round: RoundNumber) -> GameTransitionResult {
    todo!("Implement transition to bankrupt")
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
    todo!("Implement available actions query")
}

/// Get the full summary of the game state
pub fn get_full_summary(state: &GameState) -> FullGameSummary {
    todo!("Implement full game summary")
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
