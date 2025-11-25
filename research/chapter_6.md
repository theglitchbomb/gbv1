# Chapter 6: Game State Machine

## Overview

The Game state machine is the **outermost** layer of the game architecture. A game represents a complete play session of 5 rounds, tracking the overall score and progression.

**Location**: `src/game/mod.rs`, `src/game/state.rs`, `src/game/actions.rs`

## Game Phase (State Enum)

**Location**: `src/game/state.rs:16-65`

```rust
pub enum GamePhase {
    Ready,                                    // Not started yet
    RoundInProgress(RoundInProgressState),   // Active round
    BetweenRounds(BetweenRoundsState),       // Between rounds
    GameOver(GameOverState),                  // All 5 rounds completed
    Bankrupt(BankruptState),                  // Can't afford to continue
}
```

### State Transition Diagram

```
                    ┌───────────┐
                    │   Ready   │
                    │(new game) │
                    └─────┬─────┘
                          │ StartGame
                          ▼
┌──────────────────────────────────────────────────┐
│              RoundInProgress                      │
│            (rounds 1-5)                           │◄──────┐
└───────────────────────┬──────────────────────────┘       │
                        │                                   │
            Round ends (various outcomes)                   │
                        │                                   │
         ┌──────────────┼──────────────┐                   │
         │              │              │                    │
    Round 5 ends    Bankrupt      Rounds 1-4               │
         │          (MR < 10)     complete                  │
         │              │              │                    │
         ▼              ▼              ▼                    │
  ┌──────────┐   ┌───────────┐  ┌──────────────┐          │
  │ GameOver │   │ Bankrupt  │  │ BetweenRounds│──────────┘
  │(eligible)│   │(not elig.)│  │              │ StartNextRound
  └──────────┘   └───────────┘  └──────────────┘
                                       │
                                 Can't afford
                                 next round?
                                       │
                                       ▼
                                ┌───────────┐
                                │ Bankrupt  │
                                └───────────┘
```

## Phase States

### Ready State

Initial state - game hasn't started. No associated data.

### RoundInProgressState

**Location**: `src/game/state.rs:73-89`

During active round:

```rust
pub struct RoundInProgressState {
    pub round_state: RoundState,     // Nested round state machine
}
```

### BetweenRoundsState

**Location**: `src/game/state.rs:96-123`

Between rounds:

```rust
pub struct BetweenRoundsState {
    pub completed_round: RoundNumber,
    pub round_outcome: RoundOutcome,
    pub next_round: RoundNumber,
    pub current_moon_rocks: MoonRocks,
}
```

Note: `new()` returns `None` if there's no next round (after round 5).

### GameOverState

**Location**: `src/game/state.rs:130-148`

All 5 rounds completed:

```rust
pub struct GameOverState {
    pub final_score: MoonRocks,
    pub game_stats: GameStats,
    pub round_outcomes: Vec<RoundOutcome>,
    pub round_stats: Vec<RoundStats>,
}
```

**Leaderboard Eligibility**: Only games where all 5 rounds are completed qualify.

### BankruptState

**Location**: `src/game/state.rs:155-172`

Game ended early (can't afford to continue):

```rust
pub struct BankruptState {
    pub bankrupt_round: RoundNumber,
    pub final_moon_rocks: MoonRocks,
    pub game_stats: GameStats,
    pub round_outcomes: Vec<RoundOutcome>,
}
```

**Not** leaderboard eligible.

## Complete Game State

**Location**: `src/game/state.rs:296-363`

```rust
pub struct GameState {
    pub phase: GamePhase,
    pub moon_rocks: MoonRocks,                    // Primary currency/score
    pub stats: GameStats,
    pub round_history: Vec<RoundOutcome>,
    pub round_stats_history: Vec<RoundStats>,
    pub game_id: GameId,
    pub started_at: Option<u64>,                  // Unix timestamp
}
```

**Key Methods**:
```rust
impl GameState {
    pub fn new() -> Self                          // 1000 MR, Ready phase
    pub fn is_complete(&self) -> bool             // GameOver or Bankrupt
    pub fn is_leaderboard_eligible(&self) -> bool // Only GameOver
    pub fn result(&self) -> Option<GameResult>    // Final result for leaderboard
    pub fn current_round(&self) -> Option<RoundNumber>
}
```

## Game Actions

**Location**: `src/game/actions.rs:18-30`

```rust
pub enum GameAction {
    StartGame,                     // Begin round 1
    RoundAction(RoundAction),      // Delegate to round
    StartNextRound,                // Begin next round
    Quit,                          // Forfeit game
}
```

### Action Validity

| Phase | StartGame | RoundAction | StartNextRound | Quit |
|-------|-----------|-------------|----------------|------|
| Ready | Valid | Error | Error | Valid |
| RoundInProgress | Error | Valid | Error | Valid |
| BetweenRounds (can afford) | Error | Error | Valid | Valid |
| BetweenRounds (can't afford) | Error | Error | Error | Valid |
| GameOver | Error | Error | Error | Error |
| Bankrupt | Error | Error | Error | Error |

## Game Action Errors

**Location**: `src/game/actions.rs:37-55`

```rust
pub enum GameActionError {
    GameAlreadyStarted,
    GameEnded,
    NotInRound,
    RoundError(RoundActionError),
    RoundStillInProgress,
    NoMoreRounds,
    InsufficientFundsForRound { cost: u32, available: u32 },
    CannotQuit,
}
```

## Game Effects

**Location**: `src/game/actions.rs:167-203`

```rust
pub enum GameEffect {
    GameStarted { game_id: GameId },
    RoundStarted { round: RoundNumber },
    RoundCompleted { round: RoundNumber, outcome: RoundOutcome, new_moon_rocks: MoonRocks },
    GameCompleted { final_score: MoonRocks, is_leaderboard_eligible: bool },
    PlayerBankrupt { round: RoundNumber },
    PlayerQuit { round: RoundNumber },
    MoonRocksChanged { old_value: MoonRocks, new_value: MoonRocks, delta: i32 },
    RoundEffect(RoundEffect),              // Wrapped from round
}
```

## Transition Result

**Location**: `src/game/actions.rs:136-159`

```rust
pub struct GameTransitionResult {
    pub new_state: GameState,
    pub effects: Vec<GameEffect>,
}
```

## Core Apply Function

**Location**: `src/game/actions.rs:212-226`

```rust
pub fn apply_action(
    state: GameState,
    action: GameAction,
) -> Result<GameTransitionResult, GameActionError>
```

### StartGame Processing

**Location**: `src/game/actions.rs:229-253`

1. Validates in `Ready` phase
2. Records start timestamp
3. Creates `RoundState` for round 1
4. Transitions to `RoundInProgress`
5. Emits `GameStarted` and `RoundStarted` effects

### RoundAction Processing

**Location**: `src/game/actions.rs:256-363`

The most complex handler:

1. **Validates** in `RoundInProgress` phase
2. **Delegates** to `round::apply_action`
3. **Applies** `moon_rocks_delta` to game's MoonRocks
4. **Wraps** round effects as `GameEffect::RoundEffect`
5. **Emits** `MoonRocksChanged` if changed
6. **On round completion**:
   - Records in histories
   - If final round → `GameOver`
   - If bankrupt → `Bankrupt`
   - Otherwise → `BetweenRounds`

### StartNextRound Processing

**Location**: `src/game/actions.rs:366-391`

1. Validates in `BetweenRounds` phase
2. Validates affordability
3. Creates new `RoundState`
4. Transitions to `RoundInProgress`
5. Emits `RoundStarted` effect

### Quit Processing

**Location**: `src/game/actions.rs:394-416`

1. Validates game is in progress
2. Finalizes stats
3. Transitions to `Bankrupt` (not leaderboard eligible)
4. Emits `PlayerQuit` effect

## Game Statistics

**Location**: `src/game/state.rs:180-240`

```rust
pub struct GameStats {
    pub final_score: u32,
    pub best_round_net: i32,           // Tiebreaker 1
    pub best_level_points: u32,         // Tiebreaker 2
    pub starting_moon_rocks: u32,
    pub net_moon_rocks: i32,
    pub rounds_completed: u8,
    pub total_levels_completed: u32,
    pub total_points_earned: u32,
    pub total_orbs_drawn: u32,
    pub total_shop_purchases: u32,
}
```

**Key Methods**:
```rust
impl GameStats {
    pub fn new(starting_moon_rocks: u32) -> Self
    pub fn record_round(&mut self, round_stats: &RoundStats, outcome: &RoundOutcome)
    pub fn finalize(&mut self, final_moon_rocks: MoonRocks)
}
```

## Game Result (for Leaderboard)

**Location**: `src/game/state.rs:247-289`

```rust
pub struct GameResult {
    pub final_score: MoonRocks,        // Primary ranking
    pub best_round_net: i32,           // Tiebreaker 1
    pub best_level_points: u32,        // Tiebreaker 2
    pub is_eligible: bool,
    pub stats: GameStats,
}
```

**Ranking Comparison**:
```rust
impl GameResult {
    pub fn compare_rank(&self, other: &GameResult) -> std::cmp::Ordering {
        // 1. Final score (higher is better)
        // 2. Best round net (higher is better)
        // 3. Best level points (higher is better)
    }
}
```

## Game ID

**Location**: `src/game/state.rs:369-385`

```rust
pub struct GameId(pub u64);
```

Unique identifier for leaderboard tracking.

## Initialization Functions

**Location**: `src/game/actions.rs:527-544`

```rust
pub fn init_game() -> GameState
pub fn init_game_with_id(game_id: GameId) -> GameState
pub fn init_game_with_starting_rocks(starting: MoonRocks) -> GameState  // For testing
```

## Game Summary (for display)

**Location**: `src/game/state.rs:392-414`

```rust
pub struct GameSummary {
    pub moon_rocks: u32,
    pub current_round: u8,
    pub rounds_completed: u8,
    pub phase_name: &'static str,
    pub is_in_progress: bool,
    pub best_round_net: i32,
    pub best_level_points: u32,
}
```

## Full Game Summary

**Location**: `src/game/actions.rs:490-520`

Nested summaries for complete display:

```rust
pub struct FullGameSummary {
    pub game_summary: GameSummary,
    pub round_summary: Option<RoundSummary>,
    pub level_summary: Option<LevelSummary>,
}
```

## Available Actions Query

**Location**: `src/game/actions.rs:460-487`

```rust
pub fn available_actions(state: &GameState) -> Vec<GameAction>
```

Returns valid actions based on phase:
- `Ready` → `[StartGame]`
- `RoundInProgress` → Wrapped round actions + `[Quit]`
- `BetweenRounds` → `[StartNextRound]` if can afford + `[Quit]`
- `GameOver/Bankrupt` → `[]`

## Game Snapshot (for persistence)

**Location**: `src/game/actions.rs:551-573`

```rust
pub struct GameSnapshot {
    pub game_id: GameId,
    pub moon_rocks: u32,
    pub current_round: u8,
    pub rounds_completed: u8,
    pub stats: GameStats,
    pub is_complete: bool,
    pub is_leaderboard_eligible: bool,
}

pub fn create_snapshot(state: &GameState) -> GameSnapshot
```

## High-Level API (GameController)

**Location**: `src/lib.rs:206-310`

For simpler usage:

```rust
pub struct GameController {
    state: GameState,
}

impl GameController {
    pub fn new() -> Self
    pub fn state(&self) -> &GameState
    pub fn moon_rocks(&self) -> MoonRocks
    pub fn is_in_progress(&self) -> bool
    pub fn is_complete(&self) -> bool
    pub fn start_game(&mut self) -> Result<Vec<GameEffect>, GameError>
    pub fn draw_orb(&mut self) -> Result<Vec<GameEffect>, GameError>
    pub fn cash_out(&mut self) -> Result<Vec<GameEffect>, GameError>
    pub fn continue_level(&mut self) -> Result<Vec<GameEffect>, GameError>
    pub fn purchase_item(&mut self, item_id: ShopItemId) -> Result<Vec<GameEffect>, GameError>
    pub fn exit_shop(&mut self) -> Result<Vec<GameEffect>, GameError>
    pub fn start_next_round(&mut self) -> Result<Vec<GameEffect>, GameError>
    pub fn available_actions(&self) -> Vec<GameAction>
    pub fn result(&self) -> Option<GameResult>
}
```

## Integration Summary

The Game state machine coordinates everything:

1. **Owns MoonRocks** - The primary currency/score
2. **Creates and manages Rounds** - Initializes round state, passes MoonRocks
3. **Tracks history** - Round outcomes and stats
4. **Determines end conditions**:
   - After 5 rounds → GameOver (eligible)
   - Can't afford to continue → Bankrupt (not eligible)
   - Player quits → Bankrupt (not eligible)
5. **Produces GameResult** for leaderboard submission
