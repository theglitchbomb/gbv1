# Chapter 1: Architecture Overview

## Introduction

Glitch Bomb is a single-player score-based roguelike game implemented as a Rust library. The core architecture follows **Elm-style composable state machines**, providing a clean separation between state, actions, and effects.

## High-Level Architecture

The game is structured as three nested, hierarchical state machines:

```
Game (5 rounds)
└── Round (7 levels max)
    ├── Level (draw orbs until milestone)
    │   ├── Drawing
    │   ├── MilestoneReached
    │   ├── Dead
    │   └── BagDepleted
    └── Shopping (between levels)
```

### Key Architectural Principles

1. **States are immutable data structures** - Each state is represented by an enum with associated data
2. **Actions are commands** - Actions trigger state transitions without directly mutating state
3. **Transition functions are pure** - `(State, Action) -> (State, Effects)` - given the same inputs, they always produce the same outputs
4. **Effects are side-effect descriptors** - Effects communicate what happened to outer layers (UI, persistence, etc.)

## Module Organization

The codebase is organized into the following modules:

| Module | File(s) | Purpose |
|--------|---------|---------|
| `config` | `src/config.rs` | Game constants and tuning parameters |
| `currency` | `src/currency.rs` | Currency types (MoonRocks, GlitchChips, Points) |
| `orb` | `src/orb/mod.rs`, `src/orb/effects.rs` | Orb types, bag mechanics, and effect calculations |
| `shop` | `src/shop/mod.rs`, `src/shop/pricing.rs` | Shop system and dynamic pricing |
| `level` | `src/level/mod.rs`, `src/level/state.rs`, `src/level/actions.rs` | Level state machine (innermost) |
| `round` | `src/round/mod.rs`, `src/round/state.rs`, `src/round/actions.rs` | Round state machine (contains levels) |
| `game` | `src/game/mod.rs`, `src/game/state.rs`, `src/game/actions.rs` | Game state machine (outermost) |
| `leaderboard` | `src/leaderboard.rs` | Scoring and leaderboard management |

## State Machine Pattern

Each state machine follows the same pattern:

### 1. State Definition (`state.rs`)

```rust
pub enum PhaseEnum {
    StateA(StateAData),
    StateB(StateBData),
    // ...
}

pub struct CompleteState {
    pub phase: PhaseEnum,
    pub stats: Stats,
    // other metadata
}
```

### 2. Action Definition (`actions.rs`)

```rust
pub enum Action {
    ActionA,
    ActionB(Data),
    NestedAction(InnerAction),
}
```

### 3. Transition Result

```rust
pub struct TransitionResult {
    pub new_state: CompleteState,
    pub effects: Vec<Effect>,
}
```

### 4. Apply Function

```rust
pub fn apply_action(
    state: CompleteState,
    action: Action,
) -> Result<TransitionResult, ActionError> {
    validate_action(&state, &action)?;
    // perform transition
}
```

## Composition Strategy

The state machines compose through **action delegation**:

1. **GameAction** can contain `RoundAction`
2. **RoundAction** can contain `LevelAction`
3. Each layer validates, delegates, and wraps effects

Example flow for drawing an orb:
```
User: DrawOrb
  ↓
GameAction::RoundAction(RoundAction::LevelAction(LevelAction::DrawOrb))
  ↓
game::apply_action validates Game is in RoundInProgress
  ↓
round::apply_action validates Round is in PlayingLevel
  ↓
level::apply_action validates Level is in Drawing phase with non-empty bag
  ↓
Effects bubble up: LevelEffect → RoundEffect → GameEffect
```

## Entry Points

### Library Entry (`lib.rs`)

The library exposes:
- Module re-exports for all subsystems
- A `prelude` module for convenient imports
- A `GameController` high-level API wrapper
- Combined `GameError` type

### Binary Entry (`main.rs`)

A minimal CLI entry point that demonstrates library usage. The actual game logic is in the library crate.

## Data Flow

```
┌─────────────────────────────────────────────────────────┐
│                      GameState                          │
│  ┌───────────────────────────────────────────────────┐  │
│  │                  RoundState                       │  │
│  │  ┌─────────────────────────────────────────────┐  │  │
│  │  │              LevelState                     │  │  │
│  │  │  - phase: LevelPhase                        │  │  │
│  │  │  - stats: LevelStats                        │  │  │
│  │  │  - DrawingState (points, health, bag, etc.) │  │  │
│  │  └─────────────────────────────────────────────┘  │  │
│  │  - phase: RoundPhase                              │  │
│  │  - stats: RoundStats                              │  │
│  │  - purchased_orbs: PurchasedOrbs                  │  │
│  │  - shop_state: ShopState                          │  │
│  └───────────────────────────────────────────────────┘  │
│  - phase: GamePhase                                     │
│  - moon_rocks: MoonRocks                                │
│  - stats: GameStats                                     │
│  - round_history: Vec<RoundOutcome>                     │
└─────────────────────────────────────────────────────────┘
```

## Key Design Decisions

1. **Explicit States over Flags**: Instead of boolean flags, each distinct game state is a separate enum variant with its own data structure.

2. **Statistics at Every Level**: Each state machine tracks its own statistics (`LevelStats`, `RoundStats`, `GameStats`) for leaderboard calculations.

3. **Effects for Side-Effects**: Instead of performing side-effects directly, transitions return `Effect` enums that describe what happened. This enables:
   - UI updates without coupling
   - Test assertions on what occurred
   - Event logging/replay

4. **Validation First**: All `apply_action` functions validate before transitioning, returning typed errors.

5. **History Preservation**: Game and Round states maintain history (`round_history`, `level_history`) for statistics and replay.

## File Reference

| File | Lines | Key Types |
|------|-------|-----------|
| `src/lib.rs` | 332 | `GameController`, `GameError`, prelude |
| `src/main.rs` | 18 | CLI entry point |
| `src/config.rs` | 128 | Constants, helper functions |
| `src/currency.rs` | 410 | `MoonRocks`, `GlitchChips`, `Points`, `Multiplier`, `Health` |
| `src/leaderboard.rs` | 561 | `Leaderboard`, `LeaderboardEntry`, ranking functions |
| `src/game/state.rs` | 452 | `GamePhase`, `GameState`, `GameStats`, `GameResult` |
| `src/game/actions.rs` | 597 | `GameAction`, `GameEffect`, `apply_action` |
| `src/round/state.rs` | 510 | `RoundPhase`, `RoundState`, `RoundStats`, `RoundOutcome` |
| `src/round/actions.rs` | 810 | `RoundAction`, `RoundEffect`, `apply_action` |
| `src/level/state.rs` | 462 | `LevelPhase`, `LevelState`, `LevelStats`, `LevelOutcome` |
| `src/level/actions.rs` | 562 | `LevelAction`, `LevelEffect`, `apply_action` |
| `src/orb/mod.rs` | 424 | `Orb`, `OrbBag`, `OrbInstance`, `PurchasedOrbs` |
| `src/orb/effects.rs` | 360 | `OrbEffect`, `DrawResult`, effect calculations |
| `src/shop/mod.rs` | 504 | `ShopState`, `ShopCatalog`, `PurchaseResult` |
| `src/shop/pricing.rs` | 151 | Dynamic pricing calculations |
