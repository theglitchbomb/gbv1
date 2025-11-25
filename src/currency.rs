//! Currency and resource types for the game.
//!
//! The game has three main currency/resource types:
//! - **MoonRocks**: Primary score currency, persists across rounds
//! - **GlitchChips**: In-round currency for shop purchases, resets each round
//! - **Points**: Level currency, converts to MoonRocks (cash out) or GlitchChips (continue)

use std::ops::{Add, AddAssign, Sub, SubAssign};

// =============================================================================
// MOON ROCKS - Primary Score Currency
// =============================================================================

/// Moon Rocks are the primary score currency.
///
/// - Starting amount: 1,000
/// - Earned by: Cashing out (points -> MoonRocks) or MoonRock orbs
/// - Spent on: Level entry costs
/// - Final amount = Final score
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct MoonRocks(pub u32);

impl MoonRocks {
    /// Create a new MoonRocks value
    pub const fn new(amount: u32) -> Self {
        Self(amount)
    }

    /// Get the inner value
    pub const fn value(self) -> u32 {
        self.0
    }

    /// Check if there are enough moon rocks for a cost
    pub const fn can_afford(self, cost: u32) -> bool {
        self.0 >= cost
    }

    /// Saturating subtraction (floors at 0)
    pub const fn saturating_sub(self, amount: u32) -> Self {
        Self(self.0.saturating_sub(amount))
    }

    /// Saturating addition (caps at u32::MAX)
    pub const fn saturating_add(self, amount: u32) -> Self {
        Self(self.0.saturating_add(amount))
    }
}

impl Add for MoonRocks {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for MoonRocks {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl Sub for MoonRocks {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl SubAssign for MoonRocks {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

impl From<u32> for MoonRocks {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<Points> for MoonRocks {
    fn from(points: Points) -> Self {
        Self(points.0)
    }
}

// =============================================================================
// GLITCH CHIPS - In-Round Shop Currency
// =============================================================================

/// Glitch Chips are the in-round currency for shop purchases.
///
/// - Starting amount: 0 (each round)
/// - Earned by: Converting points when continuing to next level, or GlitchChips orbs
/// - Spent on: Shop purchases
/// - Resets to 0 at the start of each round
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct GlitchChips(pub u32);

impl GlitchChips {
    /// Create a new GlitchChips value
    pub const fn new(amount: u32) -> Self {
        Self(amount)
    }

    /// Get the inner value
    pub const fn value(self) -> u32 {
        self.0
    }

    /// Check if there are enough chips for a cost
    pub const fn can_afford(self, cost: u32) -> bool {
        self.0 >= cost
    }

    /// Saturating subtraction (floors at 0)
    pub const fn saturating_sub(self, amount: u32) -> Self {
        Self(self.0.saturating_sub(amount))
    }

    /// Saturating addition
    pub const fn saturating_add(self, amount: u32) -> Self {
        Self(self.0.saturating_add(amount))
    }
}

impl Add for GlitchChips {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for GlitchChips {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl Sub for GlitchChips {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl SubAssign for GlitchChips {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

impl From<u32> for GlitchChips {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<Points> for GlitchChips {
    fn from(points: Points) -> Self {
        Self(points.0)
    }
}

// =============================================================================
// POINTS - Level Currency
// =============================================================================

/// Points are the level currency, earned by drawing orbs.
///
/// - Starting amount: 0 (each level)
/// - Earned by: Drawing point orbs (affected by multiplier)
/// - Converted to: MoonRocks (cash out) or GlitchChips (continue) at 1:1
/// - Resets to 0 at the start of each level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Points(pub u32);

impl Points {
    /// Create a new Points value
    pub const fn new(amount: u32) -> Self {
        Self(amount)
    }

    /// Get the inner value
    pub const fn value(self) -> u32 {
        self.0
    }

    /// Check if milestone has been reached
    pub const fn reached_milestone(self, milestone: u32) -> bool {
        self.0 >= milestone
    }

    /// Saturating addition
    pub const fn saturating_add(self, amount: u32) -> Self {
        Self(self.0.saturating_add(amount))
    }

    /// Add points with multiplier applied
    pub fn add_with_multiplier(self, base_points: u32, multiplier: Multiplier) -> Self {
        let earned = multiplier.apply(base_points);
        Self(self.0 + earned)
    }
}

impl Add for Points {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for Points {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl From<u32> for Points {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

// =============================================================================
// MULTIPLIER - Point Multiplier
// =============================================================================

/// Multiplier affects point-generating orbs.
///
/// - Starting value: 1.0x (each level)
/// - Increased by: Multiplier orbs (additive)
/// - Resets to 1.0x at the start of each level
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Multiplier(pub f64);

impl Multiplier {
    /// Create a new Multiplier value
    pub const fn new(value: f64) -> Self {
        Self(value)
    }

    /// Get the inner value
    pub const fn value(self) -> f64 {
        self.0
    }

    /// Default starting multiplier
    pub const fn default_start() -> Self {
        Self(1.0)
    }

    /// Add to the multiplier (additive stacking)
    pub fn add(self, amount: f64) -> Self {
        Self(self.0 + amount)
    }

    /// Apply multiplier to a base point value
    /// Returns the multiplied value as a rounded u32
    pub fn apply(self, base_points: u32) -> u32 {
        (base_points as f64 * self.0).floor() as u32
    }
}

impl Default for Multiplier {
    fn default() -> Self {
        Self::default_start()
    }
}

impl From<f64> for Multiplier {
    fn from(value: f64) -> Self {
        Self(value)
    }
}

// =============================================================================
// HEALTH - Player Health
// =============================================================================

/// Health tracks the player's remaining life in a level.
///
/// - Starting value: 5 (each level)
/// - Reduced by: Bomb orbs
/// - Restored by: Health orbs (capped at max)
/// - If reduced to 0: Round is lost
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Health(pub u8);

impl Health {
    /// Create a new Health value
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Get the inner value
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Default starting health
    pub const fn default_start() -> Self {
        Self(crate::config::STARTING_HEALTH)
    }

    /// Maximum health cap
    pub const fn max() -> Self {
        Self(crate::config::MAX_HEALTH)
    }

    /// Check if the player is dead (health <= 0)
    pub const fn is_dead(self) -> bool {
        self.0 == 0
    }

    /// Check if the player is alive
    pub const fn is_alive(self) -> bool {
        self.0 > 0
    }

    /// Take damage, returning new health (saturates at 0)
    pub const fn take_damage(self, damage: u8) -> Self {
        Self(self.0.saturating_sub(damage))
    }

    /// Heal, returning new health (capped at max)
    pub fn heal(self, amount: u8) -> Self {
        Self(self.0.saturating_add(amount).min(crate::config::MAX_HEALTH))
    }
}

impl Default for Health {
    fn default() -> Self {
        Self::default_start()
    }
}

impl From<u8> for Health {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

// =============================================================================
// CONVERSION TRAITS
// =============================================================================

/// Result of a cash-out operation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CashOutResult {
    pub moon_rocks_earned: MoonRocks,
    pub points_converted: Points,
}

/// Result of a continue operation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContinueResult {
    pub glitch_chips_earned: GlitchChips,
    pub points_converted: Points,
}

/// Convert points to moon rocks (cash out)
pub fn cash_out(points: Points) -> CashOutResult {
    CashOutResult {
        moon_rocks_earned: MoonRocks::from(points),
        points_converted: points,
    }
}

/// Convert points to glitch chips (continue)
pub fn convert_to_chips(points: Points) -> ContinueResult {
    ContinueResult {
        glitch_chips_earned: GlitchChips::from(points),
        points_converted: points,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiplier_apply() {
        let mult = Multiplier::new(2.0);
        assert_eq!(mult.apply(5), 10);

        let mult = Multiplier::new(1.5);
        assert_eq!(mult.apply(7), 10); // 7 * 1.5 = 10.5 -> floor to 10
    }

    #[test]
    fn test_health_damage() {
        let health = Health::new(5);
        let damaged = health.take_damage(3);
        assert_eq!(damaged.value(), 2);

        let dead = damaged.take_damage(5);
        assert_eq!(dead.value(), 0);
        assert!(dead.is_dead());
    }

    #[test]
    fn test_health_heal_cap() {
        let health = Health::new(3);
        let healed = health.heal(5);
        assert_eq!(healed.value(), crate::config::MAX_HEALTH);
    }
}
