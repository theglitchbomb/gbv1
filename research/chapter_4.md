# Chapter 4: Level State Machine

## Overview

The Level state machine is the **innermost** game loop, representing the core gameplay of drawing orbs from a bag until a milestone is reached, the player dies, or the bag is depleted.

**Location**: `src/level/mod.rs`, `src/level/state.rs`, `src/level/actions.rs`

## Level Number

**Location**: `src/level/state.rs:14-62`

```rust
pub struct LevelNumber(pub u8);
```

Represents levels 1-7 within a round:

| Level | Entry Cost | Milestone |
|-------|------------|-----------|
| 1 | 10 MR | 12 points |
| 2 | 1 MR | 18 points |
| 3 | 2 MR | 28 points |
| 4 | 4 MR | 44 points |
| 5 | 6 MR | 70 points |
| 6 | 9 MR | 100 points |
| 7 | 13 MR | 150 points |

**Key Methods**:
```rust
impl LevelNumber {
    pub fn new(level: u8) -> Option<Self>   // Validates 1-7
    pub const fn one() -> Self              // Level 1
    pub fn next(self) -> Option<Self>       // Returns None for level 7
    pub const fn is_final(self) -> bool     // True for level 7
    pub fn entry_cost(self) -> u32          // From config
    pub fn milestone(self) -> u32           // From config
}
```

## Level Phase (State Enum)

**Location**: `src/level/state.rs:70-117`

```rust
pub enum LevelPhase {
    Drawing(DrawingState),           // Active gameplay
    MilestoneReached(MilestoneReachedState),  // Decision point
    Dead(DeadState),                 // Terminal - health reached 0
    BagDepleted(BagDepletedState),   // Terminal - bag empty before milestone
}
```

### State Transition Diagram

```
                    ┌───────────────────┐
                    │     Drawing       │
                    │  (active play)    │
                    └─────────┬─────────┘
                              │
              ┌───────────────┼───────────────┐
              │               │               │
      health = 0     points >= milestone    bag empty
              │               │               │
              ▼               ▼               ▼
        ┌─────────┐   ┌──────────────┐   ┌───────────┐
        │  Dead   │   │  Milestone   │   │   Bag     │
        │(terminal)│   │  Reached    │   │ Depleted  │
        └─────────┘   │  (decision)  │   │(terminal) │
                      └──────┬───────┘   └───────────┘
                             │
                    ┌────────┴────────┐
                    │                 │
                Cash Out          Continue
                    │                 │
                    ▼                 ▼
             (Round ends)      (Shopping phase)
```

## Phase States

### DrawingState

**Location**: `src/level/state.rs:124-180`

Active gameplay state:

```rust
pub struct DrawingState {
    pub points: Points,              // Accumulated points
    pub health: Health,              // Current health
    pub multiplier: Multiplier,      // Current multiplier
    pub bag: OrbBag,                 // Orbs to draw from
    pub bombs_consumed: u32,         // Count of bombs drawn
    pub milestone: u32,              // Target to reach
    pub draw_history: Vec<DrawRecord>, // History for replay
}
```

**Key Methods**:
```rust
impl DrawingState {
    pub fn new(level: LevelNumber, bag: OrbBag) -> Self
    pub fn milestone_reached(&self) -> bool
    pub fn is_dead(&self) -> bool
    pub fn bag_empty(&self) -> bool
    pub fn orbs_remaining(&self) -> usize
    pub fn points_needed(&self) -> u32
}
```

### MilestoneReachedState

**Location**: `src/level/state.rs:188-228`

Decision point after reaching milestone:

```rust
pub struct MilestoneReachedState {
    pub final_points: Points,
    pub final_health: Health,
    pub final_multiplier: Multiplier,
    pub remaining_bag: OrbBag,
    pub bombs_consumed: u32,
    pub milestone: u32,
    pub draw_history: Vec<DrawRecord>,
}
```

**Key Methods**:
```rust
impl MilestoneReachedState {
    pub fn from_drawing(state: DrawingState) -> Self
    pub fn cash_out_value(&self) -> MoonRocks    // points as MR
    pub fn continue_value(&self) -> GlitchChips  // points as chips
}
```

### DeadState

**Location**: `src/level/state.rs:235-247`

Terminal state when health reaches 0:

```rust
pub struct DeadState {
    pub points_at_death: Points,
    pub fatal_damage: u8,
    pub fatal_orb: OrbInstance,      // The orb that killed player
    pub bombs_consumed: u32,
    pub draw_history: Vec<DrawRecord>,
}
```

### BagDepletedState

**Location**: `src/level/state.rs:254-266`

Terminal state when bag empties before milestone:

```rust
pub struct BagDepletedState {
    pub final_points: Points,
    pub final_health: Health,
    pub milestone: u32,
    pub points_short: u32,           // How many points away
    pub draw_history: Vec<DrawRecord>,
}
```

## Draw Record

**Location**: `src/level/state.rs:272-289`

History entry for each orb draw:

```rust
pub struct DrawRecord {
    pub orb: OrbInstance,
    pub points_after: Points,
    pub health_after: Health,
    pub multiplier_after: Multiplier,
    pub orbs_remaining: usize,
    pub chips_earned: u32,
    pub moon_rocks_earned: u32,
}
```

## Level Outcome

**Location**: `src/level/state.rs:296-333`

Summary of how a level ended:

```rust
pub enum LevelOutcome {
    CashedOut { points: Points, moon_rocks_earned: MoonRocks },
    Continued { points: Points, glitch_chips_earned: GlitchChips },
    Died { points_lost: Points, fatal_damage: u8 },
    BagDepleted { points_lost: Points, points_short: u32 },
}
```

## Complete Level State

**Location**: `src/level/state.rs:390-438`

```rust
pub struct LevelState {
    pub level_number: LevelNumber,
    pub phase: LevelPhase,
    pub stats: LevelStats,
    pub chips_earned_in_level: GlitchChips,      // From orbs
    pub moon_rocks_earned_in_level: MoonRocks,   // From orbs
}
```

## Level Actions

**Location**: `src/level/actions.rs:17-27`

```rust
pub enum LevelAction {
    DrawOrb,     // Draw from bag (valid in Drawing)
    CashOut,     // Convert points to MoonRocks (valid at Milestone)
    Continue,    // Convert points to Chips (valid at Milestone, not final level)
}
```

### Action Validity

| Phase | DrawOrb | CashOut | Continue |
|-------|---------|---------|----------|
| Drawing (bag not empty) | Valid | Error | Error |
| Drawing (bag empty) | Error | Error | Error |
| MilestoneReached | Error | Valid | Valid (if not level 7) |
| Dead | Error | Error | Error |
| BagDepleted | Error | Error | Error |

## Level Action Errors

**Location**: `src/level/actions.rs:34-48`

```rust
pub enum LevelActionError {
    NotDrawingPhase,    // Can't draw - not in drawing phase
    BagEmpty,           // Can't draw - bag is empty
    NotAtMilestone,     // Can't cash out - not at milestone
    CantContinue,       // Can't continue - not at milestone
    FinalLevel,         // Can't continue - this is level 7
    LevelEnded,         // Level already ended
}
```

## Level Effects

**Location**: `src/level/actions.rs:133-170`

Side effects from level transitions:

```rust
pub enum LevelEffect {
    OrbDrawn(OrbInstance),
    PointsEarned(u32),
    DamageTaken(u8),
    HealthRestored(u8),
    MultiplierIncreased(f64),
    ChipsEarned(u32),
    MoonRocksEarned(u32),
    MilestoneReached { points: u32, milestone: u32 },
    PlayerDied { damage: u8 },
    BagDepleted { points: u32, needed: u32 },
    CashedOut { moon_rocks: MoonRocks },
    Continued { glitch_chips: GlitchChips },
}
```

## Transition Result

**Location**: `src/level/actions.rs:97-125`

```rust
pub struct LevelTransitionResult {
    pub new_state: LevelState,
    pub effects: Vec<LevelEffect>,
}
```

## Core Apply Function

**Location**: `src/level/actions.rs:180-193`

```rust
pub fn apply_action(
    state: LevelState,
    action: LevelAction,
) -> Result<LevelTransitionResult, LevelActionError>
```

### DrawOrb Processing

**Location**: `src/level/actions.rs:196-343`

The `process_draw` function:

1. **Validates** state is Drawing phase
2. **Draws** random orb from bag
3. **Creates** DrawContext with current state
4. **Calculates** orb effect
5. **Builds** DrawResult from effect
6. **Applies** draw result to get new values
7. **Updates** DrawingState
8. **Creates** DrawRecord for history
9. **Updates** stats
10. **Determines** next phase:
    - If dead → `Dead` state
    - If milestone reached → `MilestoneReached` state
    - If bag empty → `BagDepleted` state
    - Otherwise → continue `Drawing`

### CashOut Processing

**Location**: `src/level/actions.rs:346-361`

Simply emits `LevelEffect::CashedOut` with the MoonRocks value. The actual state transition to end the round happens at the Round level.

### Continue Processing

**Location**: `src/level/actions.rs:364-382`

1. Validates not at final level
2. Emits `LevelEffect::Continued` with GlitchChips value
3. Round level handles transition to shopping

## Level Statistics

**Location**: `src/level/state.rs:340-383`

```rust
pub struct LevelStats {
    pub points_earned: u32,
    pub damage_taken: u32,
    pub health_restored: u32,
    pub bombs_drawn: u32,
    pub orbs_drawn: u32,
    pub max_multiplier: f64,
    pub direct_chips: u32,
    pub direct_moon_rocks: u32,
}
```

## Initialization Functions

**Location**: `src/level/actions.rs:529-546`

```rust
pub fn init_level(level_number: LevelNumber, bag: OrbBag) -> LevelState
pub fn init_level_one() -> LevelState
pub fn init_level_with_purchases(
    level_number: LevelNumber,
    purchased_orbs: &PurchasedOrbs,
) -> LevelState
```

## Level Summary (for display)

**Location**: `src/level/actions.rs:510-522`

```rust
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
```

## Available Actions Query

**Location**: `src/level/actions.rs:427-448`

```rust
pub fn available_actions(state: &LevelState) -> Vec<LevelAction>
```

Returns valid actions based on current phase:
- `Drawing` with non-empty bag → `[DrawOrb]`
- `MilestoneReached` → `[CashOut, Continue]` or `[CashOut]` if final level
- `Dead` or `BagDepleted` → `[]`

## Integration with Round State Machine

The Level state machine is contained within the Round state machine:

1. **Round creates Level** with appropriate bag (starting or with purchases)
2. **Round delegates** `LevelAction` to Level's `apply_action`
3. **Round interprets** `LevelEffect`:
   - `CashedOut` → Round transitions to `Completed`
   - `Continued` → Round transitions to `Shopping`
   - `PlayerDied` → Round transitions to `Lost`
   - `BagDepleted` → Round transitions to `Lost`
4. **Round tracks** level outcomes in history
