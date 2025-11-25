# Chapter 9: Configuration and Constants

## Overview

The configuration module centralizes all magic numbers and tuning parameters that define the game's balance and rules. This makes it easy to adjust game balance without hunting through multiple files.

**Location**: `src/config.rs`

## Game Structure Constants

**Location**: `src/config.rs:10-17`

```rust
/// Total number of rounds in a complete game
pub const ROUNDS_PER_GAME: u8 = 5;

/// Maximum number of levels per round
pub const LEVELS_PER_ROUND: u8 = 7;

/// Starting Moon Rocks for a new game
pub const STARTING_MOON_ROCKS: u32 = 1000;
```

| Constant | Value | Description |
|----------|-------|-------------|
| `ROUNDS_PER_GAME` | 5 | Full game = 5 rounds |
| `LEVELS_PER_ROUND` | 7 | Max levels in a round |
| `STARTING_MOON_ROCKS` | 1000 | Initial currency |

## Level Configuration

**Location**: `src/config.rs:22-41`

### Health Constants

```rust
/// Starting health at the beginning of each level
pub const STARTING_HEALTH: u8 = 5;

/// Maximum health cap
pub const MAX_HEALTH: u8 = 5;

/// Starting multiplier at the beginning of each level
pub const STARTING_MULTIPLIER: f64 = 1.0;
```

### Level Entry Costs

```rust
/// Level entry costs (Moon Rocks required to enter each level)
/// Index 0 = Level 1, Index 6 = Level 7
pub const LEVEL_ENTRY_COSTS: [u32; 7] = [10, 1, 2, 4, 6, 9, 13];
```

| Level | Entry Cost | Cumulative |
|-------|------------|------------|
| 1 | 10 MR | 10 MR |
| 2 | 1 MR | 11 MR |
| 3 | 2 MR | 13 MR |
| 4 | 4 MR | 17 MR |
| 5 | 6 MR | 23 MR |
| 6 | 9 MR | 32 MR |
| 7 | 13 MR | 45 MR |

**Note**: Total cost to complete all 7 levels = 45 MR

### Level Milestones

```rust
/// Point milestones required to complete each level
/// Index 0 = Level 1, Index 6 = Level 7
pub const LEVEL_MILESTONES: [u32; 7] = [12, 18, 28, 44, 70, 100, 150];
```

| Level | Milestone | Increase from Previous |
|-------|-----------|------------------------|
| 1 | 12 | - |
| 2 | 18 | +6 (50%) |
| 3 | 28 | +10 (56%) |
| 4 | 44 | +16 (57%) |
| 5 | 70 | +26 (59%) |
| 6 | 100 | +30 (43%) |
| 7 | 150 | +50 (50%) |

### Total Round Cost

```rust
/// Total cost to complete all 7 levels in a round
pub const TOTAL_ROUND_COST: u32 = 45; // Sum of LEVEL_ENTRY_COSTS
```

## Shop Configuration

**Location**: `src/config.rs:47-48`

```rust
/// Price increase multiplier after each purchase of the same item (20%)
pub const SHOP_PRICE_INCREASE_RATE: f64 = 1.2;
```

This means each purchase increases the next price by 20%, compounding.

## Starting Bag Configuration

**Location**: `src/config.rs:53-73`

```rust
/// Number of orbs in the starting bag
pub const STARTING_BAG_SIZE: usize = 11;

/// Starting bomb values in the bag
pub const STARTING_BOMB_VALUES: [u8; 4] = [1, 1, 2, 3];

/// Starting point orb values in the bag
pub const STARTING_POINT_VALUES: [u8; 3] = [5, 5, 5];

/// Starting health orb value
pub const STARTING_HEALTH_VALUE: u8 = 1;

/// Starting multiplier orb value
pub const STARTING_MULTIPLIER_VALUE: f64 = 1.0;

/// Starting points-per-any-orb value
pub const STARTING_POINTS_PER_ANY_ORB_VALUE: u8 = 1;

/// Starting points-per-bomb-pulled value
pub const STARTING_POINTS_PER_BOMB_PULLED_VALUE: u8 = 4;
```

### Starting Bag Composition

| Orb Type | Count | Values | Total |
|----------|-------|--------|-------|
| Bomb | 4 | 1, 1, 2, 3 | 7 damage |
| Point | 3 | 5, 5, 5 | 15 base points |
| Health | 1 | 1 | 1 heal |
| Multiplier | 1 | 1.0 | +1.0x mult |
| PointsPerAnyOrb | 1 | 1 | per-orb scaling |
| PointsPerBombPulled | 1 | 4 | per-bomb scaling |
| **Total** | **11** | | |

## Helper Functions

**Location**: `src/config.rs:78-109`

### Get Level Entry Cost

```rust
/// Get the entry cost for a specific level (1-indexed)
/// Panics if level is 0 or greater than 7
#[inline]
pub fn level_entry_cost(level: u8) -> u32 {
    debug_assert!(level >= 1 && level <= 7, "Level must be between 1 and 7");
    LEVEL_ENTRY_COSTS[(level - 1) as usize]
}
```

### Get Level Milestone

```rust
/// Get the milestone for a specific level (1-indexed)
/// Panics if level is 0 or greater than 7
#[inline]
pub fn level_milestone(level: u8) -> u32 {
    debug_assert!(level >= 1 && level <= 7, "Level must be between 1 and 7");
    LEVEL_MILESTONES[(level - 1) as usize]
}
```

### Check Next Level/Round Availability

```rust
/// Check if there is a next level available
#[inline]
pub fn has_next_level(current_level: u8) -> bool {
    current_level < LEVELS_PER_ROUND
}

/// Check if there is a next round available
#[inline]
pub fn has_next_round(current_round: u8) -> bool {
    current_round < ROUNDS_PER_GAME
}
```

## Configuration Usage Throughout Codebase

### In Currency Module

```rust
// src/currency.rs
impl Health {
    pub const fn default_start() -> Self {
        Self(crate::config::STARTING_HEALTH)
    }
    
    pub fn heal(self, amount: u8) -> Self {
        Self(self.0.saturating_add(amount).min(crate::config::MAX_HEALTH))
    }
}
```

### In Game State

```rust
// src/game/state.rs
impl GameState {
    pub fn new() -> Self {
        let starting = crate::config::STARTING_MOON_ROCKS;
        Self {
            moon_rocks: MoonRocks::new(starting),
            stats: GameStats::new(starting),
            // ...
        }
    }
}
```

### In Level State

```rust
// src/level/state.rs
impl LevelNumber {
    pub fn entry_cost(self) -> u32 {
        crate::config::level_entry_cost(self.0)
    }
    
    pub fn milestone(self) -> u32 {
        crate::config::level_milestone(self.0)
    }
}
```

### In Orb Module

```rust
// src/orb/mod.rs
pub fn starting_orbs() -> Vec<Orb> {
    use crate::config::*;
    // Uses all STARTING_* constants
}
```

### In Shop Module

```rust
// src/shop/pricing.rs
use crate::config::SHOP_PRICE_INCREASE_RATE;

pub fn calculate_price(base_cost: u32, purchase_count: u32) -> u32 {
    // Uses SHOP_PRICE_INCREASE_RATE
}
```

## Balance Analysis

### Level Difficulty Progression

With starting bag (15 base points + scaling orbs):

| Level | Milestone | Base Points Available | Multiplier Needed |
|-------|-----------|----------------------|-------------------|
| 1 | 12 | 15+ | 1.0x (easy) |
| 2 | 18 | 15+ | ~1.2x |
| 3 | 28 | 15+ | ~1.9x |
| 4 | 44 | 15+ | ~3.0x |
| 5 | 70 | 15+ | ~4.7x |
| 6 | 100 | 15+ | ~6.7x |
| 7 | 150 | 15+ | ~10x |

**Note**: Scaling orbs (PointsPerAnyOrb, PointsPerBombPulled) and shop purchases help reach higher milestones.

### Risk vs Reward

- **Conservative**: Cash out early, guaranteed MoonRocks but miss shop purchases
- **Aggressive**: Continue to accumulate GlitchChips, risk death/depletion
- **Break-even**: Need to earn more than entry costs (10+1+2+4+6+9+13 = 45 MR for full round)

### Shop Economics

With 20% price increase:
- First 3 purchases of an item: base × 1.0, base × 1.2, base × 1.44
- Cumulative cost grows faster than linear
- Strategy: Spread purchases across different items vs. stack one item

## Tests

**Location**: `src/config.rs:111-127`

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_level_costs_sum() {
        let sum: u32 = LEVEL_ENTRY_COSTS.iter().sum();
        assert_eq!(sum, TOTAL_ROUND_COST);
    }

    #[test]
    fn test_milestones_increasing() {
        for i in 1..LEVEL_MILESTONES.len() {
            assert!(LEVEL_MILESTONES[i] > LEVEL_MILESTONES[i - 1]);
        }
    }
}
```

## Modifying Configuration

To adjust game balance:

1. **Easier early game**: Lower `LEVEL_MILESTONES[0..2]` or increase `STARTING_POINT_VALUES`
2. **Harder late game**: Increase `LEVEL_MILESTONES[4..6]`
3. **More risk**: Increase `STARTING_BOMB_VALUES`
4. **More resources**: Increase `STARTING_MOON_ROCKS`
5. **Cheaper shop**: Lower `SHOP_PRICE_INCREASE_RATE` (e.g., 1.15)
6. **Different scaling**: Adjust `STARTING_POINTS_PER_*_VALUE`

All changes are centralized in this single file for easy experimentation.
