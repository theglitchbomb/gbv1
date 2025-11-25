//! Leaderboard and scoring system.
//!
//! Handles game result tracking, ranking, and leaderboard management.

use crate::currency::MoonRocks;
use crate::game::{GameId, GameResult, GameStats};

use std::cmp::Ordering;

// =============================================================================
// LEADERBOARD ENTRY
// =============================================================================

/// A single entry in the leaderboard.
#[derive(Debug, Clone)]
pub struct LeaderboardEntry {
    /// Unique identifier for this entry
    pub entry_id: EntryId,
    /// Game ID that produced this result
    pub game_id: GameId,
    /// Player identifier (optional, for multiplayer)
    pub player_id: Option<PlayerId>,
    /// Final score (Moon Rocks)
    pub final_score: MoonRocks,
    /// Best single-round net Moon Rocks (tiebreaker 1)
    pub best_round_net: i32,
    /// Best single-level points (tiebreaker 2)
    pub best_level_points: u32,
    /// Full game statistics
    pub stats: GameStats,
    /// Timestamp when the game was completed
    pub completed_at: u64,
    /// Rank (1-indexed, calculated when leaderboard is sorted)
    pub rank: Option<u32>,
}

impl LeaderboardEntry {
    /// Create a new leaderboard entry from a game result
    pub fn from_game_result(
        game_id: GameId,
        result: GameResult,
        player_id: Option<PlayerId>,
        completed_at: u64,
    ) -> Option<Self> {
        // Only eligible games can be added to leaderboard
        if !result.is_eligible {
            return None;
        }

        Some(Self {
            entry_id: EntryId::generate(),
            game_id,
            player_id,
            final_score: result.final_score,
            best_round_net: result.best_round_net,
            best_level_points: result.best_level_points,
            stats: result.stats,
            completed_at,
            rank: None,
        })
    }

    /// Compare two entries for ranking
    /// Returns Ordering::Less if self ranks higher (comes before other)
    pub fn compare_rank(&self, other: &LeaderboardEntry) -> Ordering {
        // Primary: Final score (higher is better, so reversed)
        match other.final_score.cmp(&self.final_score) {
            Ordering::Equal => {}
            ord => return ord,
        }
        // Tiebreaker 1: Best round net (higher is better, so reversed)
        match other.best_round_net.cmp(&self.best_round_net) {
            Ordering::Equal => {}
            ord => return ord,
        }
        // Tiebreaker 2: Best level points (higher is better, so reversed)
        other.best_level_points.cmp(&self.best_level_points)
    }
}

// =============================================================================
// IDENTIFIERS
// =============================================================================

/// Unique identifier for a leaderboard entry
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryId(pub u64);

impl EntryId {
    /// Create a new entry ID
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Generate a new unique entry ID
    pub fn generate() -> Self {
        // TODO: Implement proper ID generation
        Self(0)
    }
}

/// Player identifier (for multiplayer scenarios)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlayerId(pub String);

impl PlayerId {
    /// Create a new player ID
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

// =============================================================================
// LEADERBOARD
// =============================================================================

/// The complete leaderboard containing all eligible game results.
#[derive(Debug, Clone, Default)]
pub struct Leaderboard {
    /// All entries, sorted by rank
    entries: Vec<LeaderboardEntry>,
    /// Whether the leaderboard is currently sorted
    is_sorted: bool,
}

impl Leaderboard {
    /// Create a new empty leaderboard
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            is_sorted: true,
        }
    }

    /// Add an entry to the leaderboard
    pub fn add_entry(&mut self, entry: LeaderboardEntry) {
        self.entries.push(entry);
        self.is_sorted = false;
    }

    /// Add a game result to the leaderboard (if eligible)
    pub fn add_game_result(
        &mut self,
        game_id: GameId,
        result: GameResult,
        player_id: Option<PlayerId>,
        completed_at: u64,
    ) -> Option<EntryId> {
        let entry = LeaderboardEntry::from_game_result(game_id, result, player_id, completed_at)?;
        let entry_id = entry.entry_id;
        self.add_entry(entry);
        Some(entry_id)
    }

    /// Sort the leaderboard and assign ranks
    pub fn sort_and_rank(&mut self) {
        todo!("Implement sorting and ranking")
    }

    /// Get the top N entries
    pub fn top(&mut self, n: usize) -> &[LeaderboardEntry] {
        self.ensure_sorted();
        &self.entries[..n.min(self.entries.len())]
    }

    /// Get all entries
    pub fn all_entries(&mut self) -> &[LeaderboardEntry] {
        self.ensure_sorted();
        &self.entries
    }

    /// Get an entry by ID
    pub fn get_entry(&self, entry_id: EntryId) -> Option<&LeaderboardEntry> {
        self.entries.iter().find(|e| e.entry_id == entry_id)
    }

    /// Get entries for a specific player
    pub fn get_player_entries(&mut self, player_id: &PlayerId) -> Vec<&LeaderboardEntry> {
        self.ensure_sorted();
        self.entries
            .iter()
            .filter(|e| e.player_id.as_ref() == Some(player_id))
            .collect()
    }

    /// Get the rank of a specific entry
    pub fn get_rank(&mut self, entry_id: EntryId) -> Option<u32> {
        self.ensure_sorted();
        self.entries
            .iter()
            .find(|e| e.entry_id == entry_id)
            .and_then(|e| e.rank)
    }

    /// Get total number of entries
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if leaderboard is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Ensure the leaderboard is sorted
    fn ensure_sorted(&mut self) {
        if !self.is_sorted {
            self.sort_and_rank();
        }
    }
}

// =============================================================================
// LEADERBOARD STATISTICS
// =============================================================================

/// Statistics about the leaderboard
#[derive(Debug, Clone, Default)]
pub struct LeaderboardStats {
    /// Total number of entries
    pub total_entries: usize,
    /// Highest score ever
    pub highest_score: u32,
    /// Average score
    pub average_score: f64,
    /// Median score
    pub median_score: u32,
    /// Standard deviation of scores
    pub score_std_dev: f64,
}

/// Calculate leaderboard statistics
pub fn calculate_stats(leaderboard: &Leaderboard) -> LeaderboardStats {
    todo!("Implement statistics calculation")
}

// =============================================================================
// RANK CALCULATIONS
// =============================================================================

/// Calculate what rank a score would achieve on the leaderboard
pub fn calculate_potential_rank(leaderboard: &mut Leaderboard, result: &GameResult) -> u32 {
    todo!("Implement potential rank calculation")
}

/// Calculate percentile for a given score
pub fn calculate_percentile(leaderboard: &mut Leaderboard, score: MoonRocks) -> f64 {
    todo!("Implement percentile calculation")
}

// =============================================================================
// LEADERBOARD QUERIES
// =============================================================================

/// Query parameters for leaderboard searches
#[derive(Debug, Clone, Default)]
pub struct LeaderboardQuery {
    /// Filter by player ID
    pub player_id: Option<PlayerId>,
    /// Minimum score
    pub min_score: Option<u32>,
    /// Maximum score
    pub max_score: Option<u32>,
    /// Time range start (unix timestamp)
    pub from_time: Option<u64>,
    /// Time range end (unix timestamp)
    pub to_time: Option<u64>,
    /// Maximum number of results
    pub limit: Option<usize>,
    /// Offset for pagination
    pub offset: Option<usize>,
}

/// Execute a query on the leaderboard
pub fn query_leaderboard<'a>(
    leaderboard: &'a mut Leaderboard,
    query: &LeaderboardQuery,
) -> Vec<&'a LeaderboardEntry> {
    todo!("Implement leaderboard query")
}

// =============================================================================
// DAILY/WEEKLY LEADERBOARDS
// =============================================================================

/// Time period for leaderboard filtering
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimePeriod {
    /// All time
    AllTime,
    /// Current day
    Daily,
    /// Current week
    Weekly,
    /// Current month
    Monthly,
}

/// Get entries for a specific time period
pub fn get_entries_for_period(
    leaderboard: &mut Leaderboard,
    period: TimePeriod,
    current_time: u64,
) -> Vec<&LeaderboardEntry> {
    todo!("Implement time period filtering")
}

// =============================================================================
// PERSISTENCE TYPES
// =============================================================================

/// Serializable leaderboard data for persistence
#[derive(Debug, Clone)]
pub struct LeaderboardData {
    pub entries: Vec<LeaderboardEntryData>,
    pub last_updated: u64,
}

/// Serializable entry data
#[derive(Debug, Clone)]
pub struct LeaderboardEntryData {
    pub entry_id: u64,
    pub game_id: u64,
    pub player_id: Option<String>,
    pub final_score: u32,
    pub best_round_net: i32,
    pub best_level_points: u32,
    pub completed_at: u64,
    // Stats are stored separately for space efficiency
}

/// Convert leaderboard to serializable format
pub fn to_data(leaderboard: &Leaderboard) -> LeaderboardData {
    todo!("Implement conversion to data format")
}

/// Create leaderboard from serialized data
pub fn from_data(data: LeaderboardData) -> Leaderboard {
    todo!("Implement conversion from data format")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_leaderboard_new() {
        let lb = Leaderboard::new();
        assert!(lb.is_empty());
    }

    #[test]
    fn test_entry_comparison() {
        // Higher score should rank higher (come before)
        let entry1 = LeaderboardEntry {
            entry_id: EntryId::new(1),
            game_id: GameId::new(1),
            player_id: None,
            final_score: MoonRocks::new(1000),
            best_round_net: 100,
            best_level_points: 50,
            stats: GameStats::default(),
            completed_at: 0,
            rank: None,
        };

        let entry2 = LeaderboardEntry {
            entry_id: EntryId::new(2),
            game_id: GameId::new(2),
            player_id: None,
            final_score: MoonRocks::new(1200),
            best_round_net: 80,
            best_level_points: 40,
            stats: GameStats::default(),
            completed_at: 0,
            rank: None,
        };

        // entry2 has higher score, so entry2.compare_rank(entry1) should be Less
        // (meaning entry2 comes before entry1)
        assert_eq!(entry2.compare_rank(&entry1), Ordering::Less);
    }
}
