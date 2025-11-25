# Chapter 8: Leaderboard System

## Overview

The leaderboard system tracks and ranks completed games, providing statistics and filtering capabilities. Only games where all 5 rounds are completed are eligible for the leaderboard.

**Location**: `src/leaderboard.rs`

## Leaderboard Entry

**Location**: `src/leaderboard.rs:15-78`

```rust
pub struct LeaderboardEntry {
    pub entry_id: EntryId,
    pub game_id: GameId,
    pub player_id: Option<PlayerId>,      // For multiplayer scenarios
    pub final_score: MoonRocks,           // Primary ranking
    pub best_round_net: i32,              // Tiebreaker 1
    pub best_level_points: u32,           // Tiebreaker 2
    pub stats: GameStats,
    pub completed_at: u64,                // Unix timestamp
    pub rank: Option<u32>,                // Calculated when sorted
}
```

### Entry Creation

```rust
pub fn from_game_result(
    game_id: GameId,
    result: GameResult,
    player_id: Option<PlayerId>,
    completed_at: u64,
) -> Option<Self>
```

Returns `None` if the game is not eligible (didn't complete all 5 rounds).

### Ranking Comparison

```rust
pub fn compare_rank(&self, other: &LeaderboardEntry) -> Ordering
```

Comparison order (all higher is better):
1. **Final Score** (MoonRocks) - Primary
2. **Best Round Net** - Tiebreaker 1
3. **Best Level Points** - Tiebreaker 2

Note: Returns `Ordering::Less` if self ranks **higher** (comes before other).

## Identifiers

**Location**: `src/leaderboard.rs:86-111`

```rust
// Unique leaderboard entry ID
pub struct EntryId(pub u64);

// Player identifier (for multiplayer)
pub struct PlayerId(pub String);
```

## Leaderboard

**Location**: `src/leaderboard.rs:118-219`

```rust
pub struct Leaderboard {
    entries: Vec<LeaderboardEntry>,
    is_sorted: bool,              // Optimization flag
}
```

### Key Methods

| Method | Description |
|--------|-------------|
| `new()` | Create empty leaderboard |
| `add_entry(entry)` | Add entry (marks as unsorted) |
| `add_game_result(...)` | Add from game result (if eligible) |
| `sort_and_rank()` | Sort and assign ranks (1-indexed) |
| `top(n)` | Get top N entries |
| `all_entries()` | Get all entries (sorted) |
| `get_entry(id)` | Get entry by ID |
| `get_player_entries(player_id)` | Get entries for a player |
| `get_rank(entry_id)` | Get rank of specific entry |
| `len()` / `is_empty()` | Size queries |

### Lazy Sorting

The leaderboard uses lazy sorting - it only sorts when needed:

```rust
fn ensure_sorted(&mut self) {
    if !self.is_sorted {
        self.sort_and_rank();
    }
}
```

## Leaderboard Statistics

**Location**: `src/leaderboard.rs:226-277`

```rust
pub struct LeaderboardStats {
    pub total_entries: usize,
    pub highest_score: u32,
    pub average_score: f64,
    pub median_score: u32,
    pub score_std_dev: f64,
}

pub fn calculate_stats(leaderboard: &Leaderboard) -> LeaderboardStats
```

## Rank Calculations

**Location**: `src/leaderboard.rs:284-324`

### Potential Rank

```rust
pub fn calculate_potential_rank(leaderboard: &mut Leaderboard, result: &GameResult) -> u32
```

Calculates what rank a score **would** achieve if added to the leaderboard.

### Percentile

```rust
pub fn calculate_percentile(leaderboard: &mut Leaderboard, score: MoonRocks) -> f64
```

Returns the percentile (0-100) - what percentage of entries have a lower score.

## Leaderboard Queries

**Location**: `src/leaderboard.rs:330-407`

```rust
pub struct LeaderboardQuery {
    pub player_id: Option<PlayerId>,
    pub min_score: Option<u32>,
    pub max_score: Option<u32>,
    pub from_time: Option<u64>,        // Unix timestamp
    pub to_time: Option<u64>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

pub fn query_leaderboard<'a>(
    leaderboard: &'a mut Leaderboard,
    query: &LeaderboardQuery,
) -> Vec<&'a LeaderboardEntry>
```

### Query Filters

- **player_id**: Filter by specific player
- **min_score / max_score**: Score range
- **from_time / to_time**: Time range
- **limit / offset**: Pagination

## Time-Based Leaderboards

**Location**: `src/leaderboard.rs:413-444`

```rust
pub enum TimePeriod {
    AllTime,
    Daily,      // Last 24 hours
    Weekly,     // Last 7 days
    Monthly,    // Last 30 days
}

pub fn get_entries_for_period<'a>(
    leaderboard: &'a mut Leaderboard,
    period: TimePeriod,
    current_time: u64,
) -> Vec<&'a LeaderboardEntry>
```

## Persistence Types

**Location**: `src/leaderboard.rs:450-517`

For serialization/storage:

```rust
pub struct LeaderboardData {
    pub entries: Vec<LeaderboardEntryData>,
    pub last_updated: u64,
}

pub struct LeaderboardEntryData {
    pub entry_id: u64,
    pub game_id: u64,
    pub player_id: Option<String>,
    pub final_score: u32,
    pub best_round_net: i32,
    pub best_level_points: u32,
    pub completed_at: u64,
}

pub fn to_data(leaderboard: &Leaderboard) -> LeaderboardData
pub fn from_data(data: LeaderboardData) -> Leaderboard
```

## Ranking Algorithm

```
                    ┌─────────────────────────────────────┐
                    │         Compare Two Entries         │
                    └───────────────────┬─────────────────┘
                                        │
                    ┌───────────────────▼───────────────────┐
                    │    Compare final_score (MoonRocks)    │
                    └───────────────────┬───────────────────┘
                                        │
                          ┌─────────────┼─────────────┐
                          │             │             │
                      Higher        Equal         Lower
                          │             │             │
                    Ranks Higher        │       Ranks Lower
                                        │
                    ┌───────────────────▼───────────────────┐
                    │    Compare best_round_net (i32)       │
                    │    (Tiebreaker 1)                     │
                    └───────────────────┬───────────────────┘
                                        │
                          ┌─────────────┼─────────────┐
                          │             │             │
                      Higher        Equal         Lower
                          │             │             │
                    Ranks Higher        │       Ranks Lower
                                        │
                    ┌───────────────────▼───────────────────┐
                    │    Compare best_level_points (u32)    │
                    │    (Tiebreaker 2)                     │
                    └───────────────────┬───────────────────┘
                                        │
                          ┌─────────────┼─────────────┐
                          │             │             │
                      Higher        Equal         Lower
                          │             │             │
                    Ranks Higher   Same Rank    Ranks Lower
```

## Eligibility Rules

A game is leaderboard eligible if:

1. **All 5 rounds were played** - Game ended via `GameOver` state, not `Bankrupt`
2. **Game wasn't quit** - Player didn't forfeit

Tracked in `GameResult::is_eligible` and checked in `LeaderboardEntry::from_game_result`.

## Integration with Game System

### 1. Game Result Production

**Location**: `src/game/state.rs:247-289`

```rust
impl GameState {
    pub fn result(&self) -> Option<GameResult> {
        if !self.is_complete() { return None; }
        Some(GameResult::from_stats(
            self.stats.clone(),
            self.is_leaderboard_eligible(),
        ))
    }
}
```

### 2. Adding to Leaderboard

```rust
let game_result = game_state.result().unwrap();
let entry_id = leaderboard.add_game_result(
    game_state.game_id,
    game_result,
    Some(player_id),
    current_timestamp,
);
```

### 3. Checking Rank

```rust
let potential_rank = calculate_potential_rank(&mut leaderboard, &game_result);
let percentile = calculate_percentile(&mut leaderboard, game_result.final_score);
```

## Usage Example

```rust
// Create leaderboard
let mut leaderboard = Leaderboard::new();

// Add completed games
for (game_id, result, player_id, timestamp) in completed_games {
    leaderboard.add_game_result(game_id, result, Some(player_id), timestamp);
}

// Get top 10
let top_10 = leaderboard.top(10);

// Query by player
let query = LeaderboardQuery {
    player_id: Some(PlayerId::new("alice")),
    limit: Some(5),
    ..Default::default()
};
let alice_scores = query_leaderboard(&mut leaderboard, &query);

// Get daily leaderboard
let daily = get_entries_for_period(&mut leaderboard, TimePeriod::Daily, current_time);

// Calculate stats
let stats = calculate_stats(&leaderboard);
println!("Highest score: {}", stats.highest_score);
println!("Average: {:.2}", stats.average_score);
```
