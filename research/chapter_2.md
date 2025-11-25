# Chapter 2: Currency System

## Overview

The currency system in Glitch Bomb consists of four main types, each serving a specific purpose in the game economy. All currency types are defined in `src/currency.rs`.

## Currency Types

### MoonRocks - Primary Score Currency

**Location**: `src/currency.rs:20-86`

```rust
pub struct MoonRocks(pub u32);
```

MoonRocks are the primary currency and ultimate score metric:

| Property | Value |
|----------|-------|
| Starting Amount | 1,000 |
| Earned By | Cashing out (points to MoonRocks), MoonRocks orbs |
| Spent On | Level entry costs |
| Final Score | Final MoonRocks value = Player's score |
| Persistence | Persists across rounds (entire game) |

**Key Operations**:
- `new(amount: u32)` - Create new MoonRocks
- `value(self)` - Get inner value
- `can_afford(self, cost: u32)` - Check affordability
- `saturating_add/sub` - Safe arithmetic that won't overflow/underflow

**Conversion**:
```rust
impl From<Points> for MoonRocks {
    fn from(points: Points) -> Self {
        Self(points.0)  // 1:1 conversion
    }
}
```

### GlitchChips - In-Round Shop Currency

**Location**: `src/currency.rs:98-164`

```rust
pub struct GlitchChips(pub u32);
```

GlitchChips are earned within rounds and used for shop purchases:

| Property | Value |
|----------|-------|
| Starting Amount | 0 (each round) |
| Earned By | Converting points when continuing, GlitchChips orbs |
| Spent On | Shop purchases |
| Reset | Resets to 0 at start of each round |

**Key Operations**: Same interface as MoonRocks (`new`, `value`, `can_afford`, `saturating_add/sub`)

**Conversion**:
```rust
impl From<Points> for GlitchChips {
    fn from(points: Points) -> Self {
        Self(points.0)  // 1:1 conversion
    }
}
```

### Points - Level Currency

**Location**: `src/currency.rs:176-224`

```rust
pub struct Points(pub u32);
```

Points are the temporary currency earned during level gameplay:

| Property | Value |
|----------|-------|
| Starting Amount | 0 (each level) |
| Earned By | Drawing point orbs (affected by multiplier) |
| Converted To | MoonRocks (cash out) OR GlitchChips (continue) |
| Reset | Resets to 0 at start of each level |

**Key Operations**:
- `reached_milestone(self, milestone: u32)` - Check if milestone reached
- `add_with_multiplier(self, base_points: u32, multiplier: Multiplier)` - Add points with multiplier applied

### Multiplier - Point Multiplier

**Location**: `src/currency.rs:235-276`

```rust
pub struct Multiplier(pub f64);
```

Multiplier affects all point-generating orbs:

| Property | Value |
|----------|-------|
| Starting Value | 1.0x |
| Increased By | Multiplier orbs (additive stacking) |
| Reset | Resets to 1.0x at start of each level |
| Affected Orbs | Point, PointsPerAnyOrb, PointsPerBombPulled |

**Key Operations**:
- `default_start()` - Returns 1.0x
- `add(self, amount: f64)` - Additive increase (e.g., 1.0 + 0.5 = 1.5x)
- `apply(self, base_points: u32) -> u32` - Apply multiplier with floor rounding

**Multiplier Calculation**:
```rust
pub fn apply(self, base_points: u32) -> u32 {
    (base_points as f64 * self.0).floor() as u32
}
```

Example: With 1.5x multiplier, 7 base points = `floor(7 * 1.5)` = `floor(10.5)` = 10

### Health - Player Life

**Location**: `src/currency.rs:288-343`

```rust
pub struct Health(pub u8);
```

Health represents the player's remaining life within a level:

| Property | Value |
|----------|-------|
| Starting Value | 5 |
| Maximum Cap | 5 |
| Reduced By | Bomb orbs |
| Restored By | Health orbs (capped at max) |
| Game Over | If reduced to 0, round is lost |
| Reset | Resets to 5 at start of each level |

**Key Operations**:
- `is_dead(self)` - Check if health is 0
- `is_alive(self)` - Check if health > 0
- `take_damage(self, damage: u8)` - Reduce health (saturates at 0)
- `heal(self, amount: u8)` - Restore health (caps at max)

**Healing Cap Logic**:
```rust
pub fn heal(self, amount: u8) -> Self {
    Self(self.0.saturating_add(amount).min(crate::config::MAX_HEALTH))
}
```

## Conversion Functions

**Location**: `src/currency.rs:349-377`

### Cash Out Result
```rust
pub struct CashOutResult {
    pub moon_rocks_earned: MoonRocks,
    pub points_converted: Points,
}

pub fn cash_out(points: Points) -> CashOutResult
```
Converts points to MoonRocks at 1:1 ratio. Used when player chooses to cash out at milestone.

### Continue Result
```rust
pub struct ContinueResult {
    pub glitch_chips_earned: GlitchChips,
    pub points_converted: Points,
}

pub fn convert_to_chips(points: Points) -> ContinueResult
```
Converts points to GlitchChips at 1:1 ratio. Used when player chooses to continue to next level.

## Currency Flow Diagram

```
                    ┌──────────────┐
                    │  Start Game  │
                    │  1000 MR     │
                    └──────┬───────┘
                           │
        ┌──────────────────▼──────────────────┐
        │           ROUND START               │
        │   GlitchChips = 0 (reset)           │
        └──────────────────┬──────────────────┘
                           │
        ┌──────────────────▼──────────────────┐
        │           LEVEL START               │
        │   Points = 0, Health = 5, Mult = 1x │
        └──────────────────┬──────────────────┘
                           │
                    ┌──────▼──────┐
                    │  Draw Orbs  │◄────────────┐
                    └──────┬──────┘             │
                           │                    │
              ┌────────────┼────────────┐       │
              ▼            ▼            ▼       │
        ┌──────────┐ ┌──────────┐ ┌──────────┐ │
        │ Points   │ │ Bombs    │ │ Currency │ │
        │ earned   │ │ damage   │ │ orbs     │ │
        │ (× mult) │ │ health   │ │ MR/Chips │ │
        └────┬─────┘ └────┬─────┘ └────┬─────┘ │
             │            │            │        │
             └────────────┼────────────┘        │
                          │                     │
                    ┌─────▼─────┐               │
                    │ Milestone │──Not yet──────┘
                    │ Reached?  │
                    └─────┬─────┘
                          │ Yes
                    ┌─────▼─────┐
                    │  CHOICE   │
                    └───┬───┬───┘
              Cash Out  │   │  Continue
                        │   │
                ┌───────▼┐ ┌▼───────┐
                │ Points │ │ Points │
                │   →    │ │   →    │
                │MoonRock│ │GlChips │
                │(1:1)   │ │(1:1)   │
                └───┬────┘ └────┬───┘
                    │           │
            Round Ends    Shop → Next Level
```

## Within the Architecture

The currency system provides the foundational value types that:

1. **Flow through all state machines** - MoonRocks live at Game level, Points at Level level
2. **Enable decision points** - Can player afford next level? Is milestone reached?
3. **Drive scoring** - Final MoonRocks = player score
4. **Support shop economy** - GlitchChips enable purchases

## Implementation Notes

1. **All types implement Copy** - These are small value types, copied rather than moved
2. **Saturating arithmetic** - Operations don't panic on overflow/underflow
3. **Type safety** - Different currencies are distinct types, preventing mixing
4. **Public inner values** - The inner `u32`/`u8`/`f64` is public for flexibility but accessors are preferred
