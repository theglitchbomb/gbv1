//! Level state types and data structures.
//!
//! This module defines the state machine for a single level,
//! following Elm-style architecture with explicit states and transitions.

use crate::currency::{GlitchChips, Health, MoonRocks, Multiplier, Points};
use crate::orb::{OrbBag, OrbInstance};

// =============================================================================
// LEVEL NUMBER
// =============================================================================

/// Level number (1-7)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LevelNumber(pub u8);

impl LevelNumber {
    /// Create a new level number (validates 1-7)
    pub fn new(level: u8) -> Option<Self> {
        if level >= 1 && level <= 7 {
            Some(Self(level))
        } else {
            None
        }
    }

    /// Create level 1 (start of round)
    pub const fn one() -> Self {
        Self(1)
    }

    /// Get the raw level number
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Get the next level number, if any
    pub fn next(self) -> Option<Self> {
        Self::new(self.0 + 1)
    }

    /// Check if this is the final level
    pub const fn is_final(self) -> bool {
        self.0 == 7
    }

    /// Get the entry cost for this level
    pub fn entry_cost(self) -> u32 {
        crate::config::level_entry_cost(self.0)
    }

    /// Get the milestone for this level
    pub fn milestone(self) -> u32 {
        crate::config::level_milestone(self.0)
    }
}

impl Default for LevelNumber {
    fn default() -> Self {
        Self::one()
    }
}

// =============================================================================
// LEVEL PHASE - State Machine States
// =============================================================================

/// The current phase of a level.
/// This is the main state enum for the level state machine.
#[derive(Debug, Clone, PartialEq)]
pub enum LevelPhase {
    /// Player is actively drawing orbs
    /// This is the main gameplay state
    Drawing(DrawingState),

    /// Player has reached the milestone
    /// Waiting for decision: Cash Out or Continue
    MilestoneReached(MilestoneReachedState),

    /// Level ended due to player death (health reached 0)
    Dead(DeadState),

    /// Level ended due to empty bag before reaching milestone
    BagDepleted(BagDepletedState),
}

impl LevelPhase {
    /// Check if the level is still in progress (drawing)
    pub fn is_in_progress(&self) -> bool {
        matches!(self, LevelPhase::Drawing(_))
    }

    /// Check if the level has ended (any terminal state)
    pub fn is_ended(&self) -> bool {
        !self.is_in_progress()
    }

    /// Check if the level was lost (death or bag depleted)
    pub fn is_lost(&self) -> bool {
        matches!(self, LevelPhase::Dead(_) | LevelPhase::BagDepleted(_))
    }

    /// Check if the player is waiting to make a decision
    pub fn is_awaiting_decision(&self) -> bool {
        matches!(self, LevelPhase::MilestoneReached(_))
    }

    /// Get the current points (available in all states)
    pub fn current_points(&self) -> Points {
        match self {
            LevelPhase::Drawing(s) => s.points,
            LevelPhase::MilestoneReached(s) => s.final_points,
            LevelPhase::Dead(s) => s.points_at_death,
            LevelPhase::BagDepleted(s) => s.final_points,
        }
    }
}

// =============================================================================
// DRAWING STATE - Active gameplay
// =============================================================================

/// State during active orb drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingState {
    /// Current points accumulated
    pub points: Points,
    /// Current health
    pub health: Health,
    /// Current multiplier
    pub multiplier: Multiplier,
    /// Current orb bag
    pub bag: OrbBag,
    /// Number of bombs consumed this level
    pub bombs_consumed: u32,
    /// The milestone to reach
    pub milestone: u32,
    /// History of draws this level (for replay/display)
    pub draw_history: Vec<DrawRecord>,
}

impl DrawingState {
    /// Create a new drawing state for a level
    pub fn new(level: LevelNumber, bag: OrbBag) -> Self {
        Self {
            points: Points::default(),
            health: Health::default(),
            multiplier: Multiplier::default(),
            bag,
            bombs_consumed: 0,
            milestone: level.milestone(),
            draw_history: Vec::new(),
        }
    }

    /// Check if the milestone has been reached
    pub fn milestone_reached(&self) -> bool {
        self.points.reached_milestone(self.milestone)
    }

    /// Check if the player is dead
    pub fn is_dead(&self) -> bool {
        self.health.is_dead()
    }

    /// Check if the bag is empty
    pub fn bag_empty(&self) -> bool {
        self.bag.is_empty()
    }

    /// Get the number of orbs remaining
    pub fn orbs_remaining(&self) -> usize {
        self.bag.len()
    }

    /// Calculate points still needed to reach milestone
    pub fn points_needed(&self) -> u32 {
        self.milestone.saturating_sub(self.points.value())
    }
}

// =============================================================================
// MILESTONE REACHED STATE - Decision point
// =============================================================================

/// State when player has reached the milestone and must decide.
#[derive(Debug, Clone, PartialEq)]
pub struct MilestoneReachedState {
    /// Final points at milestone
    pub final_points: Points,
    /// Final health at milestone
    pub final_health: Health,
    /// Final multiplier at milestone
    pub final_multiplier: Multiplier,
    /// Remaining bag at milestone
    pub remaining_bag: OrbBag,
    /// Bombs consumed during level
    pub bombs_consumed: u32,
    /// The milestone that was reached
    pub milestone: u32,
    /// Draw history for this level
    pub draw_history: Vec<DrawRecord>,
}

impl MilestoneReachedState {
    /// Create from a drawing state that reached milestone
    pub fn from_drawing(state: DrawingState) -> Self {
        Self {
            final_points: state.points,
            final_health: state.health,
            final_multiplier: state.multiplier,
            remaining_bag: state.bag,
            bombs_consumed: state.bombs_consumed,
            milestone: state.milestone,
            draw_history: state.draw_history,
        }
    }

    /// Calculate Moon Rocks that would be earned from cashing out
    pub fn cash_out_value(&self) -> MoonRocks {
        MoonRocks::from(self.final_points)
    }

    /// Calculate Glitch Chips that would be earned from continuing
    pub fn continue_value(&self) -> GlitchChips {
        GlitchChips::from(self.final_points)
    }
}

// =============================================================================
// DEAD STATE - Level lost due to death
// =============================================================================

/// State when player has died (health reached 0).
#[derive(Debug, Clone, PartialEq)]
pub struct DeadState {
    /// Points at time of death (lost)
    pub points_at_death: Points,
    /// The fatal damage amount
    pub fatal_damage: u8,
    /// The bomb that killed the player
    pub fatal_orb: OrbInstance,
    /// Bombs consumed before death
    pub bombs_consumed: u32,
    /// Draw history up to death
    pub draw_history: Vec<DrawRecord>,
}

// =============================================================================
// BAG DEPLETED STATE - Level lost due to empty bag
// =============================================================================

/// State when bag is empty but milestone not reached.
#[derive(Debug, Clone, PartialEq)]
pub struct BagDepletedState {
    /// Points at bag depletion (lost)
    pub final_points: Points,
    /// Health at bag depletion
    pub final_health: Health,
    /// Milestone that was not reached
    pub milestone: u32,
    /// How many more points were needed
    pub points_short: u32,
    /// Draw history
    pub draw_history: Vec<DrawRecord>,
}

// =============================================================================
// DRAW RECORD - History of a single draw
// =============================================================================

/// Record of a single orb draw for history/replay.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawRecord {
    /// The orb that was drawn
    pub orb: OrbInstance,
    /// Points after this draw
    pub points_after: Points,
    /// Health after this draw
    pub health_after: Health,
    /// Multiplier after this draw
    pub multiplier_after: Multiplier,
    /// Orbs remaining after this draw
    pub orbs_remaining: usize,
    /// Glitch Chips earned from this draw (if any)
    pub chips_earned: u32,
    /// Moon Rocks earned from this draw (if any)
    pub moon_rocks_earned: u32,
}

// =============================================================================
// LEVEL OUTCOME - Result summary
// =============================================================================

/// Summary of how a level ended.
#[derive(Debug, Clone, PartialEq)]
pub enum LevelOutcome {
    /// Player cashed out
    CashedOut {
        points: Points,
        moon_rocks_earned: MoonRocks,
    },
    /// Player continued to next level
    Continued {
        points: Points,
        glitch_chips_earned: GlitchChips,
    },
    /// Player died
    Died {
        points_lost: Points,
        fatal_damage: u8,
    },
    /// Bag depleted before milestone
    BagDepleted {
        points_lost: Points,
        points_short: u32,
    },
}

impl LevelOutcome {
    /// Check if the outcome was successful (not lost)
    pub fn is_success(&self) -> bool {
        matches!(self, LevelOutcome::CashedOut { .. } | LevelOutcome::Continued { .. })
    }

    /// Check if the round should end after this outcome
    pub fn ends_round(&self) -> bool {
        matches!(
            self,
            LevelOutcome::CashedOut { .. } | LevelOutcome::Died { .. } | LevelOutcome::BagDepleted { .. }
        )
    }
}

// =============================================================================
// LEVEL STATS - Statistics for a level
// =============================================================================

/// Statistics tracked during a level (for leaderboard).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LevelStats {
    /// Total points earned
    pub points_earned: u32,
    /// Total damage taken
    pub damage_taken: u32,
    /// Total health restored
    pub health_restored: u32,
    /// Bombs drawn
    pub bombs_drawn: u32,
    /// Orbs drawn total
    pub orbs_drawn: u32,
    /// Maximum multiplier reached
    pub max_multiplier: f64,
    /// Glitch Chips earned directly
    pub direct_chips: u32,
    /// Moon Rocks earned directly
    pub direct_moon_rocks: u32,
}

impl LevelStats {
    /// Create new level stats
    pub fn new() -> Self {
        Self::default()
    }

    /// Record an orb draw
    pub fn record_draw(&mut self, points: u32, damage: u32, healed: u32, was_bomb: bool) {
        self.orbs_drawn += 1;
        self.points_earned += points;
        self.damage_taken += damage;
        self.health_restored += healed;
        if was_bomb {
            self.bombs_drawn += 1;
        }
    }

    /// Update max multiplier
    pub fn update_max_multiplier(&mut self, mult: f64) {
        if mult > self.max_multiplier {
            self.max_multiplier = mult;
        }
    }
}

// =============================================================================
// COMPLETE LEVEL STATE
// =============================================================================

/// Complete state for a level, including metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelState {
    /// Current level number
    pub level_number: LevelNumber,
    /// Current phase
    pub phase: LevelPhase,
    /// Statistics for this level
    pub stats: LevelStats,
    /// Glitch Chips earned during this level (from orbs)
    pub chips_earned_in_level: GlitchChips,
    /// Moon Rocks earned during this level (from orbs)
    pub moon_rocks_earned_in_level: MoonRocks,
}

impl LevelState {
    /// Create a new level state
    pub fn new(level_number: LevelNumber, bag: OrbBag) -> Self {
        Self {
            level_number,
            phase: LevelPhase::Drawing(DrawingState::new(level_number, bag)),
            stats: LevelStats::new(),
            chips_earned_in_level: GlitchChips::default(),
            moon_rocks_earned_in_level: MoonRocks::default(),
        }
    }

    /// Check if the level is complete
    pub fn is_complete(&self) -> bool {
        self.phase.is_ended()
    }

    /// Get the outcome if complete
    /// Note: This returns None while level is in Drawing phase.
    /// The outcome is set when player chooses CashOut/Continue, not at milestone.
    pub fn outcome(&self) -> Option<LevelOutcome> {
        match &self.phase {
            LevelPhase::Drawing(_) => None,
            LevelPhase::MilestoneReached(_) => None, // Waiting for player decision
            LevelPhase::Dead(state) => Some(LevelOutcome::Died {
                points_lost: state.points_at_death,
                fatal_damage: state.fatal_damage,
            }),
            LevelPhase::BagDepleted(state) => Some(LevelOutcome::BagDepleted {
                points_lost: state.final_points,
                points_short: state.points_short,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_level_number_validation() {
        assert!(LevelNumber::new(1).is_some());
        assert!(LevelNumber::new(7).is_some());
        assert!(LevelNumber::new(0).is_none());
        assert!(LevelNumber::new(8).is_none());
    }

    #[test]
    fn test_level_number_next() {
        let l1 = LevelNumber::one();
        let l2 = l1.next().unwrap();
        assert_eq!(l2.value(), 2);

        let l7 = LevelNumber::new(7).unwrap();
        assert!(l7.next().is_none());
    }
}
