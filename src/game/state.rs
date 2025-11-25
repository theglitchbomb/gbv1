//! Game state types and data structures.
//!
//! This module defines the state machine for a complete game,
//! which contains 5 rounds and tracks the overall score.

use crate::currency::MoonRocks;
use crate::round::{RoundNumber, RoundOutcome, RoundState, RoundStats};

// =============================================================================
// GAME PHASE - State Machine States
// =============================================================================

/// The current phase of a game.
/// This is the main state enum for the game state machine.
#[derive(Debug, Clone)]
pub enum GamePhase {
    /// Game is ready to start (hasn't begun yet)
    Ready,

    /// A round is in progress (nested round state machine)
    RoundInProgress(RoundInProgressState),

    /// Between rounds (round just ended, next round not started)
    BetweenRounds(BetweenRoundsState),

    /// Game has ended (all 5 rounds completed)
    GameOver(GameOverState),

    /// Game ended early due to bankruptcy (0 Moon Rocks)
    Bankrupt(BankruptState),
}

impl GamePhase {
    /// Check if the game is still in progress
    pub fn is_in_progress(&self) -> bool {
        matches!(
            self,
            GamePhase::Ready
                | GamePhase::RoundInProgress(_)
                | GamePhase::BetweenRounds(_)
        )
    }

    /// Check if the game has ended
    pub fn is_ended(&self) -> bool {
        matches!(self, GamePhase::GameOver(_) | GamePhase::Bankrupt(_))
    }

    /// Check if the game result is eligible for leaderboard
    /// Only games where all 5 rounds are completed qualify
    pub fn is_leaderboard_eligible(&self) -> bool {
        matches!(self, GamePhase::GameOver(_))
    }

    /// Get phase name for display
    pub fn phase_name(&self) -> &'static str {
        match self {
            GamePhase::Ready => "Ready",
            GamePhase::RoundInProgress(_) => "Round In Progress",
            GamePhase::BetweenRounds(_) => "Between Rounds",
            GamePhase::GameOver(_) => "Game Over",
            GamePhase::Bankrupt(_) => "Bankrupt",
        }
    }
}

// =============================================================================
// ROUND IN PROGRESS STATE
// =============================================================================

/// State during active round gameplay.
/// Contains the nested round state machine.
#[derive(Debug, Clone)]
pub struct RoundInProgressState {
    /// The nested round state
    pub round_state: RoundState,
}

impl RoundInProgressState {
    /// Create a new round in progress state
    pub fn new(round_state: RoundState) -> Self {
        Self { round_state }
    }

    /// Get the current round number
    pub fn current_round(&self) -> RoundNumber {
        self.round_state.round_number
    }
}

// =============================================================================
// BETWEEN ROUNDS STATE
// =============================================================================

/// State between rounds.
#[derive(Debug, Clone)]
pub struct BetweenRoundsState {
    /// Round that just completed
    pub completed_round: RoundNumber,
    /// Outcome of the completed round
    pub round_outcome: RoundOutcome,
    /// Next round number
    pub next_round: RoundNumber,
    /// Current Moon Rocks
    pub current_moon_rocks: MoonRocks,
}

impl BetweenRoundsState {
    /// Create a new between rounds state
    pub fn new(
        completed_round: RoundNumber,
        round_outcome: RoundOutcome,
        current_moon_rocks: MoonRocks,
    ) -> Option<Self> {
        let next_round = completed_round.next()?;
        Some(Self {
            completed_round,
            round_outcome,
            next_round,
            current_moon_rocks,
        })
    }
}

// =============================================================================
// GAME OVER STATE
// =============================================================================

/// State when game completed successfully (all 5 rounds played).
#[derive(Debug, Clone)]
pub struct GameOverState {
    /// Final score (Moon Rocks)
    pub final_score: MoonRocks,
    /// Statistics for the game
    pub game_stats: GameStats,
    /// Outcome for each round
    pub round_outcomes: Vec<RoundOutcome>,
    /// Stats for each round
    pub round_stats: Vec<RoundStats>,
}

impl GameOverState {
    /// Check if this game qualifies for the leaderboard
    /// All 5 rounds must have been played
    pub fn is_leaderboard_eligible(&self) -> bool {
        self.round_outcomes.len() == 5
    }
}

// =============================================================================
// BANKRUPT STATE
// =============================================================================

/// State when game ended due to bankruptcy.
#[derive(Debug, Clone)]
pub struct BankruptState {
    /// Round at which bankruptcy occurred
    pub bankrupt_round: RoundNumber,
    /// Final Moon Rocks (0 or very low)
    pub final_moon_rocks: MoonRocks,
    /// Statistics up to bankruptcy
    pub game_stats: GameStats,
    /// Outcomes for completed rounds
    pub round_outcomes: Vec<RoundOutcome>,
}

impl BankruptState {
    /// Bankrupt games do NOT qualify for leaderboard
    pub fn is_leaderboard_eligible(&self) -> bool {
        false
    }
}

// =============================================================================
// GAME STATS - Statistics for the full game
// =============================================================================

/// Statistics tracked across the entire game.
/// Used for leaderboard ranking.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameStats {
    /// Final score (Moon Rocks)
    pub final_score: u32,
    /// Best single-round net Moon Rocks (tiebreaker 1)
    pub best_round_net: i32,
    /// Best single-level points (tiebreaker 2)
    pub best_level_points: u32,
    /// Starting Moon Rocks
    pub starting_moon_rocks: u32,
    /// Net change in Moon Rocks
    pub net_moon_rocks: i32,
    /// Rounds completed
    pub rounds_completed: u8,
    /// Total levels completed
    pub total_levels_completed: u32,
    /// Total points earned
    pub total_points_earned: u32,
    /// Total orbs drawn
    pub total_orbs_drawn: u32,
    /// Total shop purchases
    pub total_shop_purchases: u32,
}

impl GameStats {
    /// Create new game stats
    pub fn new(starting_moon_rocks: u32) -> Self {
        Self {
            starting_moon_rocks,
            ..Default::default()
        }
    }

    /// Update stats after a round completes
    pub fn record_round(&mut self, round_stats: &RoundStats, outcome: &RoundOutcome) {
        self.rounds_completed += 1;

        // Update best round net (tiebreaker 1)
        let round_net = outcome.net_moon_rocks();
        if round_net > self.best_round_net {
            self.best_round_net = round_net;
        }

        // Update best level points (tiebreaker 2)
        if round_stats.best_level_points > self.best_level_points {
            self.best_level_points = round_stats.best_level_points;
        }

        // Accumulate totals
        self.total_levels_completed += round_stats.highest_level as u32;
        self.total_points_earned += round_stats.total_points;
        self.total_orbs_drawn += round_stats.total_orbs_drawn;
        self.total_shop_purchases += round_stats.shop_purchases;
    }

    /// Finalize stats at game end
    pub fn finalize(&mut self, final_moon_rocks: MoonRocks) {
        self.final_score = final_moon_rocks.value();
        self.net_moon_rocks = final_moon_rocks.value() as i32 - self.starting_moon_rocks as i32;
    }
}

// =============================================================================
// GAME RESULT - Final result for leaderboard
// =============================================================================

/// Final game result for leaderboard submission.
#[derive(Debug, Clone)]
pub struct GameResult {
    /// Final score (primary ranking)
    pub final_score: MoonRocks,
    /// Best round net (tiebreaker 1)
    pub best_round_net: i32,
    /// Best level points (tiebreaker 2)
    pub best_level_points: u32,
    /// Whether this game is eligible for leaderboard
    pub is_eligible: bool,
    /// Full game statistics
    pub stats: GameStats,
}

impl GameResult {
    /// Create a game result from game stats
    pub fn from_stats(stats: GameStats, is_eligible: bool) -> Self {
        Self {
            final_score: MoonRocks::new(stats.final_score),
            best_round_net: stats.best_round_net,
            best_level_points: stats.best_level_points,
            is_eligible,
            stats,
        }
    }

    /// Compare two game results for leaderboard ordering
    /// Returns Ordering::Greater if self ranks higher
    pub fn compare_rank(&self, other: &GameResult) -> std::cmp::Ordering {
        // Primary: Final score (higher is better)
        match self.final_score.cmp(&other.final_score) {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        // Tiebreaker 1: Best round net (higher is better)
        match self.best_round_net.cmp(&other.best_round_net) {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        // Tiebreaker 2: Best level points (higher is better)
        self.best_level_points.cmp(&other.best_level_points)
    }
}

// =============================================================================
// COMPLETE GAME STATE
// =============================================================================

/// Complete state for a game, including all metadata.
#[derive(Debug, Clone)]
pub struct GameState {
    /// Current phase
    pub phase: GamePhase,
    /// Current Moon Rocks (primary currency/score)
    pub moon_rocks: MoonRocks,
    /// Statistics for this game
    pub stats: GameStats,
    /// Outcomes for completed rounds
    pub round_history: Vec<RoundOutcome>,
    /// Stats for completed rounds
    pub round_stats_history: Vec<RoundStats>,
    /// Unique game ID (for leaderboard)
    pub game_id: GameId,
    /// Timestamp when game started
    pub started_at: Option<u64>,
}

impl GameState {
    /// Create a new game state
    pub fn new() -> Self {
        let starting = crate::config::STARTING_MOON_ROCKS;
        Self {
            phase: GamePhase::Ready,
            moon_rocks: MoonRocks::new(starting),
            stats: GameStats::new(starting),
            round_history: Vec::new(),
            round_stats_history: Vec::new(),
            game_id: GameId::generate(),
            started_at: None,
        }
    }

    /// Check if the game is complete
    pub fn is_complete(&self) -> bool {
        self.phase.is_ended()
    }

    /// Check if the game is eligible for leaderboard
    pub fn is_leaderboard_eligible(&self) -> bool {
        self.phase.is_leaderboard_eligible()
    }

    /// Get the final result if game is complete
    pub fn result(&self) -> Option<GameResult> {
        if !self.is_complete() {
            return None;
        }
        Some(GameResult::from_stats(
            self.stats.clone(),
            self.is_leaderboard_eligible(),
        ))
    }

    /// Get the current round number (if in a round)
    pub fn current_round(&self) -> Option<RoundNumber> {
        match &self.phase {
            GamePhase::RoundInProgress(s) => Some(s.current_round()),
            _ => None,
        }
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// GAME ID
// =============================================================================

/// Unique identifier for a game session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameId(pub u64);

impl GameId {
    /// Create a new game ID
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Generate a new unique game ID
    pub fn generate() -> Self {
        // In a real implementation, this would use a proper ID generation strategy
        // For now, we'll use a placeholder
        Self(0) // TODO: Implement proper ID generation
    }
}

// =============================================================================
// GAME SUMMARY - For display
// =============================================================================

/// Summary of game state for display.
#[derive(Debug, Clone)]
pub struct GameSummary {
    pub moon_rocks: u32,
    pub current_round: u8,
    pub rounds_completed: u8,
    pub phase_name: &'static str,
    pub is_in_progress: bool,
    pub best_round_net: i32,
    pub best_level_points: u32,
}

/// Get a summary of the current game state
pub fn get_game_summary(state: &GameState) -> GameSummary {
    GameSummary {
        moon_rocks: state.moon_rocks.value(),
        current_round: state.current_round().map(|r| r.value()).unwrap_or(0),
        rounds_completed: state.stats.rounds_completed,
        phase_name: state.phase.phase_name(),
        is_in_progress: state.phase.is_in_progress(),
        best_round_net: state.stats.best_round_net,
        best_level_points: state.stats.best_level_points,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_state_new() {
        let state = GameState::new();
        assert_eq!(state.moon_rocks.value(), crate::config::STARTING_MOON_ROCKS);
        assert!(matches!(state.phase, GamePhase::Ready));
    }

    #[test]
    fn test_game_result_comparison() {
        let result1 = GameResult {
            final_score: MoonRocks::new(1000),
            best_round_net: 100,
            best_level_points: 50,
            is_eligible: true,
            stats: GameStats::default(),
        };

        let result2 = GameResult {
            final_score: MoonRocks::new(1000),
            best_round_net: 150,
            best_level_points: 50,
            is_eligible: true,
            stats: GameStats::default(),
        };

        // result2 has higher best_round_net, so should rank higher
        assert_eq!(
            result2.compare_rank(&result1),
            std::cmp::Ordering::Greater
        );
    }
}
