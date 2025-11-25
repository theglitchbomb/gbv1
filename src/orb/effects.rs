//! Orb effect calculations and application.
//!
//! This module handles the pure calculation of orb effects
//! and the side effects they produce.

use crate::currency::{GlitchChips, Health, MoonRocks, Multiplier, Points};
use crate::orb::{DrawContext, Orb, OrbInstance};

// =============================================================================
// ORB EFFECT - Result of drawing an orb
// =============================================================================

/// The effect produced by drawing an orb.
/// This is a pure data structure representing what changes should occur.
#[derive(Debug, Clone, PartialEq)]
pub enum OrbEffect {
    /// Damage to the player
    Damage {
        amount: u8,
        /// Whether this kills the player (health would reach 0)
        is_lethal: bool,
    },

    /// Points earned (after multiplier)
    PointsEarned {
        base_points: u32,
        multiplier_used: Multiplier,
        final_points: u32,
    },

    /// Health restored
    HealthRestored {
        amount: u8,
        /// Actual amount healed (may be less due to cap)
        actual_healed: u8,
        /// New health value
        new_health: Health,
    },

    /// Multiplier increased
    MultiplierIncreased {
        increase: f64,
        new_multiplier: Multiplier,
    },

    /// Glitch Chips earned directly
    ChipsEarned { amount: u32 },

    /// Moon Rocks earned directly
    MoonRocksEarned { amount: u32 },
}

// =============================================================================
// EFFECT CALCULATION
// =============================================================================

/// Calculate the effect of drawing an orb given the current context.
///
/// This is a pure function - it doesn't modify any state, just calculates
/// what the effect would be.
pub fn calculate_effect(orb: &Orb, context: &DrawContext, current_health: Health) -> OrbEffect {
    todo!("Implement effect calculation")
}

/// Calculate the effect of a bomb orb
fn calculate_bomb_effect(damage: u8, current_health: Health) -> OrbEffect {
    todo!("Implement bomb effect calculation")
}

/// Calculate the effect of a point orb
fn calculate_point_effect(base_points: u8, multiplier: Multiplier) -> OrbEffect {
    todo!("Implement point effect calculation")
}

/// Calculate the effect of a health orb
fn calculate_health_effect(heal_amount: u8, current_health: Health) -> OrbEffect {
    todo!("Implement health effect calculation")
}

/// Calculate the effect of a multiplier orb
fn calculate_multiplier_effect(increase: f64, current_multiplier: Multiplier) -> OrbEffect {
    todo!("Implement multiplier effect calculation")
}

/// Calculate the effect of a points-per-any-orb orb
fn calculate_points_per_any_orb_effect(
    value: u8,
    orbs_remaining: usize,
    multiplier: Multiplier,
) -> OrbEffect {
    todo!("Implement points-per-any-orb effect calculation")
}

/// Calculate the effect of a points-per-bomb-pulled orb
fn calculate_points_per_bomb_pulled_effect(
    value: u8,
    bombs_consumed: u32,
    multiplier: Multiplier,
) -> OrbEffect {
    todo!("Implement points-per-bomb-pulled effect calculation")
}

/// Calculate the effect of a glitch chips orb
fn calculate_chips_effect(amount: u32) -> OrbEffect {
    todo!("Implement chips effect calculation")
}

/// Calculate the effect of a moon rocks orb
fn calculate_moon_rocks_effect(amount: u32) -> OrbEffect {
    todo!("Implement moon rocks effect calculation")
}

// =============================================================================
// AGGREGATED EFFECTS
// =============================================================================

/// Aggregated effects from a single orb draw.
/// Contains all the changes that need to be applied to the game state.
#[derive(Debug, Clone, Default)]
pub struct DrawResult {
    /// The orb that was drawn
    pub orb_drawn: Option<OrbInstance>,

    /// Points to add
    pub points_delta: u32,

    /// Health change (negative for damage, positive for heal)
    pub health_delta: i8,

    /// Multiplier change (additive)
    pub multiplier_delta: f64,

    /// Glitch Chips to add
    pub chips_delta: u32,

    /// Moon Rocks to add
    pub moon_rocks_delta: u32,

    /// Whether this draw killed the player
    pub is_lethal: bool,

    /// Whether a bomb was consumed
    pub bomb_consumed: bool,

    /// Detailed effect for display/logging
    pub effect_detail: Option<OrbEffect>,
}

impl DrawResult {
    /// Create an empty draw result (for when bag is empty)
    pub fn empty() -> Self {
        Self::default()
    }

    /// Create a draw result indicating death
    pub fn death(orb: OrbInstance, damage: u8) -> Self {
        Self {
            orb_drawn: Some(orb),
            health_delta: -(damage as i8),
            is_lethal: true,
            bomb_consumed: true,
            ..Default::default()
        }
    }
}

/// Apply a draw result to calculate new state values.
/// Returns a struct with all the new values.
#[derive(Debug, Clone, Copy)]
pub struct AppliedDrawResult {
    pub new_points: Points,
    pub new_health: Health,
    pub new_multiplier: Multiplier,
    pub new_chips: GlitchChips,
    pub new_moon_rocks: MoonRocks,
    pub is_dead: bool,
}

/// Apply a draw result to current state values
pub fn apply_draw_result(
    result: &DrawResult,
    current_points: Points,
    current_health: Health,
    current_multiplier: Multiplier,
    current_chips: GlitchChips,
    current_moon_rocks: MoonRocks,
) -> AppliedDrawResult {
    todo!("Implement draw result application")
}

// =============================================================================
// PREVIEW / SIMULATION
// =============================================================================

/// Preview what would happen if a specific orb was drawn.
/// Does not modify any state - purely for UI/AI purposes.
pub fn preview_draw(
    orb: &Orb,
    context: &DrawContext,
    current_health: Health,
) -> OrbEffect {
    calculate_effect(orb, context, current_health)
}

/// Calculate the expected value of a bag (for AI/strategy)
/// Returns the average points expected from drawing all orbs
pub fn calculate_bag_expected_value(
    bag: &super::OrbBag,
    initial_multiplier: Multiplier,
    initial_health: Health,
) -> f64 {
    todo!("Implement expected value calculation")
}

/// Calculate the probability of survival given current bag state
pub fn calculate_survival_probability(
    bag: &super::OrbBag,
    current_health: Health,
) -> f64 {
    todo!("Implement survival probability calculation")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_draw_result_default() {
        let result = DrawResult::empty();
        assert!(!result.is_lethal);
        assert_eq!(result.points_delta, 0);
    }
}
