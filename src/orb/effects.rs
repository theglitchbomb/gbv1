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
    match orb {
        Orb::Bomb(damage) => calculate_bomb_effect(*damage, current_health),
        Orb::Point(base_points) => calculate_point_effect(*base_points, context.multiplier),
        Orb::Health(heal_amount) => calculate_health_effect(*heal_amount, current_health),
        Orb::Multiplier(increase) => calculate_multiplier_effect(*increase, context.multiplier),
        Orb::PointsPerAnyOrb(value) => {
            calculate_points_per_any_orb_effect(*value, context.orbs_remaining, context.multiplier)
        }
        Orb::PointsPerBombPulled(value) => {
            calculate_points_per_bomb_pulled_effect(*value, context.bombs_consumed, context.multiplier)
        }
        Orb::GlitchChips(amount) => calculate_chips_effect(*amount),
        Orb::MoonRocks(amount) => calculate_moon_rocks_effect(*amount),
    }
}

/// Calculate the effect of a bomb orb
fn calculate_bomb_effect(damage: u8, current_health: Health) -> OrbEffect {
    let new_health = current_health.take_damage(damage);
    OrbEffect::Damage {
        amount: damage,
        is_lethal: new_health.is_dead(),
    }
}

/// Calculate the effect of a point orb
fn calculate_point_effect(base_points: u8, multiplier: Multiplier) -> OrbEffect {
    let final_points = multiplier.apply(base_points as u32);
    OrbEffect::PointsEarned {
        base_points: base_points as u32,
        multiplier_used: multiplier,
        final_points,
    }
}

/// Calculate the effect of a health orb
fn calculate_health_effect(heal_amount: u8, current_health: Health) -> OrbEffect {
    let new_health = current_health.heal(heal_amount);
    let actual_healed = new_health.value() - current_health.value();
    OrbEffect::HealthRestored {
        amount: heal_amount,
        actual_healed,
        new_health,
    }
}

/// Calculate the effect of a multiplier orb
fn calculate_multiplier_effect(increase: f64, current_multiplier: Multiplier) -> OrbEffect {
    let new_multiplier = current_multiplier.add(increase);
    OrbEffect::MultiplierIncreased {
        increase,
        new_multiplier,
    }
}

/// Calculate the effect of a points-per-any-orb orb
fn calculate_points_per_any_orb_effect(
    value: u8,
    orbs_remaining: usize,
    multiplier: Multiplier,
) -> OrbEffect {
    // Formula: orbs_remaining * value * multiplier
    let base_points = (orbs_remaining as u32) * (value as u32);
    let final_points = multiplier.apply(base_points);
    OrbEffect::PointsEarned {
        base_points,
        multiplier_used: multiplier,
        final_points,
    }
}

/// Calculate the effect of a points-per-bomb-pulled orb
fn calculate_points_per_bomb_pulled_effect(
    value: u8,
    bombs_consumed: u32,
    multiplier: Multiplier,
) -> OrbEffect {
    // Formula: bombs_consumed * value * multiplier
    let base_points = bombs_consumed * (value as u32);
    let final_points = multiplier.apply(base_points);
    OrbEffect::PointsEarned {
        base_points,
        multiplier_used: multiplier,
        final_points,
    }
}

/// Calculate the effect of a glitch chips orb
fn calculate_chips_effect(amount: u32) -> OrbEffect {
    OrbEffect::ChipsEarned { amount }
}

/// Calculate the effect of a moon rocks orb
fn calculate_moon_rocks_effect(amount: u32) -> OrbEffect {
    OrbEffect::MoonRocksEarned { amount }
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
    // Calculate new points
    let new_points = current_points.saturating_add(result.points_delta);
    
    // Calculate new health
    let new_health = if result.health_delta >= 0 {
        current_health.heal(result.health_delta as u8)
    } else {
        current_health.take_damage((-result.health_delta) as u8)
    };
    
    // Calculate new multiplier
    let new_multiplier = current_multiplier.add(result.multiplier_delta);
    
    // Calculate new chips
    let new_chips = current_chips.saturating_add(result.chips_delta);
    
    // Calculate new moon rocks
    let new_moon_rocks = current_moon_rocks.saturating_add(result.moon_rocks_delta);
    
    AppliedDrawResult {
        new_points,
        new_health,
        new_multiplier,
        new_chips,
        new_moon_rocks,
        is_dead: new_health.is_dead(),
    }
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
    _initial_health: Health,
) -> f64 {
    // Simple approximation: sum up expected points from point orbs
    // This is a simplified calculation - a full implementation would
    // need to simulate many possible draw orders
    let orbs = bag.peek_all();
    let mut expected_points = 0.0;
    
    for orb_instance in orbs {
        match orb_instance.orb {
            super::Orb::Point(base) => {
                expected_points += initial_multiplier.apply(base as u32) as f64;
            }
            super::Orb::PointsPerAnyOrb(value) => {
                // Average remaining orbs assumption
                let avg_remaining = orbs.len() / 2;
                expected_points += initial_multiplier.apply((avg_remaining as u32) * (value as u32)) as f64;
            }
            super::Orb::PointsPerBombPulled(value) => {
                // Average bombs consumed assumption
                let avg_bombs = bag.count_bombs() / 2;
                expected_points += initial_multiplier.apply((avg_bombs as u32) * (value as u32)) as f64;
            }
            super::Orb::Multiplier(m) => {
                // Multiplier increases future point value
                expected_points *= 1.0 + (m / initial_multiplier.value());
            }
            _ => {}
        }
    }
    
    expected_points
}

/// Calculate the probability of survival given current bag state
pub fn calculate_survival_probability(
    bag: &super::OrbBag,
    current_health: Health,
) -> f64 {
    let total_bomb_damage = bag.total_bomb_damage();
    let health_value = current_health.value() as u32;
    
    // If total bomb damage is less than health, we can definitely survive
    if total_bomb_damage < health_value {
        return 1.0;
    }
    
    // Simple approximation: probability decreases as bomb damage exceeds health
    // This is a simplified model - a full implementation would need
    // to calculate actual probabilities based on draw orders
    let damage_ratio = health_value as f64 / total_bomb_damage as f64;
    
    // Also factor in health orbs
    let health_orbs: u32 = bag.peek_all()
        .iter()
        .filter_map(|o| match o.orb {
            super::Orb::Health(h) => Some(h as u32),
            _ => None,
        })
        .sum();
    
    let effective_health_ratio = (health_value + health_orbs) as f64 / total_bomb_damage as f64;
    
    // Clamp between 0 and 1
    effective_health_ratio.min(1.0).max(0.0)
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
