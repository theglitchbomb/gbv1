//! Game configuration constants and tuning parameters.
//!
//! This module contains all the magic numbers and configuration values
//! that define the game's balance and rules.

// =============================================================================
// GAME STRUCTURE
// =============================================================================

/// Total number of rounds in a complete game
pub const ROUNDS_PER_GAME: u8 = 5;

/// Maximum number of levels per round
pub const LEVELS_PER_ROUND: u8 = 7;

/// Starting Moon Rocks for a new game
pub const STARTING_MOON_ROCKS: u32 = 1000;

// =============================================================================
// LEVEL CONFIGURATION
// =============================================================================

/// Starting health at the beginning of each level
pub const STARTING_HEALTH: u8 = 5;

/// Maximum health cap
pub const MAX_HEALTH: u8 = 5;

/// Starting multiplier at the beginning of each level
pub const STARTING_MULTIPLIER: f64 = 1.0;

/// Level entry costs (Moon Rocks required to enter each level)
/// Index 0 = Level 1, Index 6 = Level 7
pub const LEVEL_ENTRY_COSTS: [u32; 7] = [10, 1, 2, 4, 6, 9, 13];

/// Point milestones required to complete each level
/// Index 0 = Level 1, Index 6 = Level 7
pub const LEVEL_MILESTONES: [u32; 7] = [12, 18, 28, 44, 70, 100, 150];

/// Total cost to complete all 7 levels in a round
pub const TOTAL_ROUND_COST: u32 = 45; // Sum of LEVEL_ENTRY_COSTS

// =============================================================================
// SHOP CONFIGURATION
// =============================================================================

/// Price increase multiplier after each purchase of the same item (20%)
pub const SHOP_PRICE_INCREASE_RATE: f64 = 1.2;

// =============================================================================
// STARTING BAG CONFIGURATION
// =============================================================================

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

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

/// Get the entry cost for a specific level (1-indexed)
///
/// # Panics
/// Panics if level is 0 or greater than 7
#[inline]
pub fn level_entry_cost(level: u8) -> u32 {
    debug_assert!(level >= 1 && level <= 7, "Level must be between 1 and 7");
    LEVEL_ENTRY_COSTS[(level - 1) as usize]
}

/// Get the milestone for a specific level (1-indexed)
///
/// # Panics
/// Panics if level is 0 or greater than 7
#[inline]
pub fn level_milestone(level: u8) -> u32 {
    debug_assert!(level >= 1 && level <= 7, "Level must be between 1 and 7");
    LEVEL_MILESTONES[(level - 1) as usize]
}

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

#[cfg(test)]
mod tests {
    use super::*;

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
