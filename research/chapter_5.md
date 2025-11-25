# Chapter 5: Round State Machine

## Overview

The Round state machine is the **middle layer** of the game architecture. A round represents a complete attempt from Level 1 through up to Level 7, including shop visits between levels.

**Location**: `src/round/mod.rs`, `src/round/state.rs`, `src/round/actions.rs`

## Round Number

**Location**: `src/round/state.rs:16-54`

```rust
pub struct RoundNumber(pub u8);
```

Represents rounds 1-5 within a game:

| Round | Characteristics |
|-------|-----------------|
| 1-4 | Has next round available |
| 5 | Final round (`is_final()` returns true) |

**Key Methods**:
```rust
impl RoundNumber {
    pub fn new(round: u8) -> Option<Self>   // Validates 1-5
    pub const fn one() -> Self              // Round 1
    pub fn next(self) -> Option<Self>       // Returns None for round 5
    pub const fn is_final(self) -> bool     // True for round 5
}
```

## Round Phase (State Enum)

**Location**: `src/round/state.rs:62-118`

```rust
pub enum RoundPhase {
    AwaitingStart(AwaitingStartState),    // Waiting to pay entry
    PlayingLevel(PlayingLevelState),       // In a level
    Shopping(ShoppingState),               // Between levels
    Completed(RoundCompletedState),        // Cashed out successfully
    Lost(RoundLostState),                  // Death or bag depleted
    ForcedCashOut(ForcedCashOutState),     // Couldn't afford next level
}
```

### State Transition Diagram

```
┌─────────────────────┐
│   AwaitingStart     │
│  (pay entry cost)   │
└──────────┬──────────┘
           │ StartRound
           ▼
┌─────────────────────┐
│   PlayingLevel      │◄───────────────────────────┐
│  (level 1-7)        │                            │
└──────────┬──────────┘                            │
           │                                       │
   ┌───────┴───────┬────────────────┐              │
   │               │                │              │
CashOut      Death/BagDepleted   Continue         │
   │               │                │              │
   ▼               ▼                ▼              │
┌──────┐     ┌─────────┐     ┌──────────┐         │
│Compl-│     │  Lost   │     │ Shopping │         │
│eted │     │         │     │          │─────────┤
└──────┘     └─────────┘     └────┬─────┘         │
                                  │               │
                            Can afford            │
                            next level?           │
                                  │               │
                            ┌─────┴─────┐         │
                           Yes         No         │
                            │           │         │
                            │     ┌─────▼─────┐   │
                            └─────┤ExitShop   │───┘
                                  └───────────┘
                                        │
                                  (if can't afford)
                                        ▼
                                ┌───────────────┐
                                │ ForcedCashOut │
                                └───────────────┘
```

## Phase States

### AwaitingStartState

**Location**: `src/round/state.rs:126-143`

Before round begins:

```rust
pub struct AwaitingStartState {
    pub entry_cost: u32,     // Level 1 cost (10 MR)
    pub can_afford: bool,    // Pre-calculated affordability
}
```

### PlayingLevelState

**Location**: `src/round/state.rs:151-178`

During active level play:

```rust
pub struct PlayingLevelState {
    pub level_state: LevelState,        // Nested level state machine
    pub round_chips: GlitchChips,       // Accumulated chips this round
    pub moon_rocks_from_orbs: MoonRocks, // MR earned from orbs
    pub costs_paid: u32,                // Level costs paid so far
}
```

### ShoppingState

**Location**: `src/round/state.rs:185-223`

Between levels (shop phase):

```rust
pub struct ShoppingState {
    pub shop: ShopState,                 // Shop prices/purchase counts
    pub available_chips: GlitchChips,    // Current chip balance
    pub level_completed: LevelNumber,    // Just finished this level
    pub next_level: LevelNumber,         // About to start this level
    pub next_level_cost: u32,            // Entry cost for next level
    pub moon_rocks_from_orbs: MoonRocks,
    pub costs_paid: u32,
}
```

### RoundCompletedState

**Location**: `src/round/state.rs:230-262`

Successful cash out:

```rust
pub struct RoundCompletedState {
    pub cash_out_level: LevelNumber,
    pub points_cashed_out: u32,
    pub moon_rocks_from_cash_out: MoonRocks,
    pub moon_rocks_from_orbs: MoonRocks,
    pub total_moon_rocks_earned: MoonRocks,
    pub costs_paid: u32,
    pub net_moon_rocks: i32,             // Total earned - costs paid
    pub level_stats: Vec<LevelStats>,
    pub best_level_points: u32,
}
```

**Net Calculation**:
```rust
pub fn calculate_net(
    moon_rocks_from_cash_out: MoonRocks,
    moon_rocks_from_orbs: MoonRocks,
    costs_paid: u32,
) -> i32 {
    (moon_rocks_from_cash_out.value() + moon_rocks_from_orbs.value()) as i32
        - costs_paid as i32
}
```

### RoundLostState

**Location**: `src/round/state.rs:269-294`

Death or bag depletion:

```rust
pub struct RoundLostState {
    pub reason: RoundLossReason,
    pub loss_level: LevelNumber,
    pub points_lost: u32,
    pub costs_paid: u32,
    pub moon_rocks_from_orbs: MoonRocks,  // Still count!
    pub net_moon_rocks: i32,              // Typically negative
    pub level_stats: Vec<LevelStats>,
}

pub enum RoundLossReason {
    Death { fatal_damage: u8 },
    BagDepleted { points_short: u32 },
}
```

### ForcedCashOutState

**Location**: `src/round/state.rs:302-322`

Couldn't afford next level:

```rust
pub struct ForcedCashOutState {
    pub cash_out_level: LevelNumber,
    pub points_cashed_out: u32,
    pub moon_rocks_from_cash_out: MoonRocks,
    pub moon_rocks_from_orbs: MoonRocks,
    pub total_moon_rocks_earned: MoonRocks,
    pub costs_paid: u32,
    pub net_moon_rocks: i32,
    pub level_stats: Vec<LevelStats>,
    pub unaffordable_cost: u32,
}
```

## Round Outcome

**Location**: `src/round/state.rs:328-365`

Summary of how a round ended:

```rust
pub enum RoundOutcome {
    CashedOut { level: LevelNumber, moon_rocks_earned: MoonRocks, net: i32 },
    ForcedCashOut { level: LevelNumber, moon_rocks_earned: MoonRocks, net: i32 },
    Lost { level: LevelNumber, reason: RoundLossReason, net: i32 },
}
```

All outcomes include `net_moon_rocks()` for leaderboard calculations.

## Complete Round State

**Location**: `src/round/state.rs:420-475`

```rust
pub struct RoundState {
    pub round_number: RoundNumber,
    pub phase: RoundPhase,
    pub stats: RoundStats,
    pub purchased_orbs: PurchasedOrbs,    // Accumulates across levels
    pub shop_state: ShopState,            // Price scaling
    pub level_history: Vec<LevelOutcome>, // Completed levels
}
```

## Round Actions

**Location**: `src/round/actions.rs:19-32`

```rust
pub enum RoundAction {
    StartRound,                    // Pay entry cost, begin level 1
    LevelAction(LevelAction),      // Delegate to level
    ShopPurchase(ShopItemId),      // Buy from shop
    ExitShop,                      // Leave shop, start next level
}
```

### Action Validity

| Phase | StartRound | LevelAction | ShopPurchase | ExitShop |
|-------|------------|-------------|--------------|----------|
| AwaitingStart (can afford) | Valid | Error | Error | Error |
| AwaitingStart (can't afford) | Error | Error | Error | Error |
| PlayingLevel | Error | Valid | Error | Error |
| Shopping (can afford next) | Error | Error | Valid | Valid |
| Shopping (can't afford next) | Error | Error | Valid | Error |
| Completed/Lost/ForcedCashOut | Error | Error | Error | Error |

## Round Action Errors

**Location**: `src/round/actions.rs:38-59`

```rust
pub enum RoundActionError {
    NotAwaitingStart,
    InsufficientFundsToStart { cost: u32, available: u32 },
    NotPlayingLevel,
    LevelError(LevelActionError),
    NotShopping,
    InsufficientChips { cost: u32, available: u32 },
    ShopItemNotFound(ShopItemId),
    CannotAffordNextLevel { cost: u32, available: u32 },
    RoundEnded,
}
```

## Round Effects

**Location**: `src/round/actions.rs:185-233`

```rust
pub enum RoundEffect {
    RoundStarted { cost: u32 },
    LevelStarted { level: LevelNumber, cost: u32 },
    LevelCompleted { level: LevelNumber, points: u32 },
    ShopEntered { chips_available: GlitchChips },
    ItemPurchased { item_id: ShopItemId, cost: u32, orb: Orb },
    ShopExited { level_cost_paid: u32 },
    CashedOut { level: LevelNumber, moon_rocks: MoonRocks },
    ForcedCashOut { level: LevelNumber, moon_rocks: MoonRocks, unaffordable_cost: u32 },
    RoundLost { level: LevelNumber, reason: RoundLossReason },
    RoundEnded { outcome: RoundOutcome },
    LevelEffect(LevelEffect),          // Wrapped from level
}
```

## Transition Result

**Location**: `src/round/actions.rs:146-177`

```rust
pub struct RoundTransitionResult {
    pub new_state: RoundState,
    pub effects: Vec<RoundEffect>,
    pub moon_rocks_delta: i32,     // Change in MR (positive=earned, negative=spent)
}
```

## Core Apply Function

**Location**: `src/round/actions.rs:242-257`

```rust
pub fn apply_action(
    state: RoundState,
    action: RoundAction,
    moon_rocks: MoonRocks,        // Current MR balance (from Game)
) -> Result<RoundTransitionResult, RoundActionError>
```

Note: `moon_rocks` is passed in because it's owned by the Game level, not the Round.

### StartRound Processing

**Location**: `src/round/actions.rs:260-297`

1. Validates in `AwaitingStart` phase
2. Validates affordability
3. Creates initial bag from `OrbBag::starting_bag()`
4. Creates `LevelState` for level 1
5. Transitions to `PlayingLevel`
6. Returns delta of `-entry_cost`

### LevelAction Processing

**Location**: `src/round/actions.rs:300-478`

The most complex handler:

1. **Delegates** to `level::apply_action`
2. **Wraps** level effects as `RoundEffect::LevelEffect`
3. **Interprets** terminal level effects:
   - `CashedOut` → Transition to `Completed`
   - `Continued` → Transition to `Shopping`
   - `PlayerDied` → Transition to `Lost`
   - `BagDepleted` → Transition to `Lost`
4. **Tracks** direct currency gains from orbs

### ShopPurchase Processing

**Location**: `src/round/actions.rs:481-537`

1. Validates in `Shopping` phase
2. Delegates to `shop::attempt_purchase`
3. Updates chip balance
4. Adds orb to `purchased_orbs`
5. Records purchase in stats
6. Returns `ItemPurchased` effect

### ExitShop Processing

**Location**: `src/round/actions.rs:540-583`

1. Validates in `Shopping` phase
2. Validates can afford next level
3. Builds new bag with `purchased_orbs.build_bag()`
4. Creates new `LevelState` for next level
5. Transitions to `PlayingLevel`
6. Returns delta of `-next_level_cost`

## Round Statistics

**Location**: `src/round/state.rs:372-413`

```rust
pub struct RoundStats {
    pub net_moon_rocks: i32,       // Tiebreaker 1
    pub best_level_points: u32,    // Tiebreaker 2
    pub highest_level: u8,
    pub total_points: u32,
    pub total_orbs_drawn: u32,
    pub bombs_survived: u32,
    pub shop_purchases: u32,
}
```

## Initialization Functions

**Location**: `src/round/actions.rs:754-761`

```rust
pub fn init_round(round_number: RoundNumber, moon_rocks: MoonRocks) -> RoundState
pub fn init_round_one(moon_rocks: MoonRocks) -> RoundState
```

## Round Summary (for display)

**Location**: `src/round/actions.rs:737-747`

```rust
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
```

## Available Actions Query

**Location**: `src/round/actions.rs:654-686`

```rust
pub fn available_actions(state: &RoundState, moon_rocks: MoonRocks) -> Vec<RoundAction>
```

Returns valid actions based on phase and affordability:
- `AwaitingStart` (can afford) → `[StartRound]`
- `PlayingLevel` → Wrapped level actions
- `Shopping` → `[ShopPurchase(affordable_items)..., ExitShop]` if can afford next level

## Affordability Check

**Location**: `src/round/actions.rs:768-793`

```rust
pub fn check_continue_affordability(
    current_level: LevelNumber,
    moon_rocks: MoonRocks,
) -> ContinueAffordability

pub struct ContinueAffordability {
    pub can_afford: bool,
    pub next_level_cost: u32,
    pub available_moon_rocks: u32,
    pub shortfall: u32,
}
```

## Integration with Game State Machine

The Round state machine is contained within the Game state machine:

1. **Game creates Round** via `init_round` with current MoonRocks
2. **Game delegates** `RoundAction` to Round's `apply_action`
3. **Game interprets** `RoundTransitionResult`:
   - Applies `moon_rocks_delta` to game's MoonRocks
   - Wraps effects as `GameEffect::RoundEffect`
   - Checks for round completion
4. **On round completion**:
   - Records in `round_history` and `round_stats_history`
   - Determines next game phase (BetweenRounds, GameOver, Bankrupt)
