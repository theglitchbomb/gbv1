//! Round state types and data structures.
//!
//! This module defines the state machine for a single round,
//! which contains multiple levels and shop visits.

use crate::currency::{GlitchChips, MoonRocks};
use crate::level::{LevelNumber, LevelOutcome, LevelState, LevelStats};
use crate::orb::PurchasedOrbs;
use crate::shop::ShopState;

// =============================================================================
// ROUND NUMBER
// =============================================================================

/// Round number (1-5)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoundNumber(pub u8);

impl RoundNumber {
    /// Create a new round number (validates 1-5)
    pub fn new(round: u8) -> Option<Self> {
        if round >= 1 && round <= 5 {
            Some(Self(round))
        } else {
            None
        }
    }

    /// Create round 1 (start of game)
    pub const fn one() -> Self {
        Self(1)
    }

    /// Get the raw round number
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Get the next round number, if any
    pub fn next(self) -> Option<Self> {
        Self::new(self.0 + 1)
    }

    /// Check if this is the final round
    pub const fn is_final(self) -> bool {
        self.0 == 5
    }
}

impl Default for RoundNumber {
    fn default() -> Self {
        Self::one()
    }
}

// =============================================================================
// ROUND PHASE - State Machine States
// =============================================================================

/// The current phase of a round.
/// This is the main state enum for the round state machine.
#[derive(Debug, Clone)]
pub enum RoundPhase {
    /// Waiting to start the round (pay entry cost)
    AwaitingStart(AwaitingStartState),

    /// Playing a level (nested level state machine)
    PlayingLevel(PlayingLevelState),

    /// Shopping between levels
    Shopping(ShoppingState),

    /// Round completed successfully (cashed out)
    Completed(RoundCompletedState),

    /// Round lost (death or bag depleted)
    Lost(RoundLostState),

    /// Round ended due to insufficient funds for next level
    ForcedCashOut(ForcedCashOutState),
}

impl RoundPhase {
    /// Check if the round is still in progress
    pub fn is_in_progress(&self) -> bool {
        matches!(
            self,
            RoundPhase::AwaitingStart(_)
                | RoundPhase::PlayingLevel(_)
                | RoundPhase::Shopping(_)
        )
    }

    /// Check if the round has ended
    pub fn is_ended(&self) -> bool {
        matches!(
            self,
            RoundPhase::Completed(_) | RoundPhase::Lost(_) | RoundPhase::ForcedCashOut(_)
        )
    }

    /// Check if the round was successful
    pub fn is_successful(&self) -> bool {
        matches!(self, RoundPhase::Completed(_) | RoundPhase::ForcedCashOut(_))
    }

    /// Get phase name for display
    pub fn phase_name(&self) -> &'static str {
        match self {
            RoundPhase::AwaitingStart(_) => "Awaiting Start",
            RoundPhase::PlayingLevel(_) => "Playing Level",
            RoundPhase::Shopping(_) => "Shopping",
            RoundPhase::Completed(_) => "Completed",
            RoundPhase::Lost(_) => "Lost",
            RoundPhase::ForcedCashOut(_) => "Forced Cash Out",
        }
    }
}

// =============================================================================
// AWAITING START STATE
// =============================================================================

/// State before the round has started.
/// Player must pay entry cost to begin Level 1.
#[derive(Debug, Clone)]
pub struct AwaitingStartState {
    /// Cost to start the round (Level 1 entry)
    pub entry_cost: u32,
    /// Whether the player can afford to start
    pub can_afford: bool,
}

impl AwaitingStartState {
    /// Create a new awaiting start state
    pub fn new(available_moon_rocks: MoonRocks) -> Self {
        let entry_cost = crate::config::level_entry_cost(1);
        Self {
            entry_cost,
            can_afford: available_moon_rocks.can_afford(entry_cost),
        }
    }
}

// =============================================================================
// PLAYING LEVEL STATE
// =============================================================================

/// State during active level gameplay.
/// Contains the nested level state machine.
#[derive(Debug, Clone)]
pub struct PlayingLevelState {
    /// The nested level state
    pub level_state: LevelState,
    /// Glitch Chips accumulated this round
    pub round_chips: GlitchChips,
    /// Moon Rocks earned from orbs this round
    pub moon_rocks_from_orbs: MoonRocks,
    /// Level costs paid so far this round
    pub costs_paid: u32,
}

impl PlayingLevelState {
    /// Create a new playing level state
    pub fn new(level_state: LevelState) -> Self {
        Self {
            level_state,
            round_chips: GlitchChips::default(),
            moon_rocks_from_orbs: MoonRocks::default(),
            costs_paid: 0,
        }
    }

    /// Get the current level number
    pub fn current_level(&self) -> LevelNumber {
        self.level_state.level_number
    }
}

// =============================================================================
// SHOPPING STATE
// =============================================================================

/// State during the shop phase between levels.
#[derive(Debug, Clone)]
pub struct ShoppingState {
    /// The shop state (prices, purchase counts)
    pub shop: ShopState,
    /// Current Glitch Chips available for spending
    pub available_chips: GlitchChips,
    /// Level just completed
    pub level_completed: LevelNumber,
    /// Next level to play
    pub next_level: LevelNumber,
    /// Cost to enter next level
    pub next_level_cost: u32,
    /// Moon Rocks earned from orbs this round
    pub moon_rocks_from_orbs: MoonRocks,
    /// Level costs paid so far
    pub costs_paid: u32,
}

impl ShoppingState {
    /// Create a new shopping state
    pub fn new(
        shop: ShopState,
        available_chips: GlitchChips,
        level_completed: LevelNumber,
        moon_rocks_from_orbs: MoonRocks,
        costs_paid: u32,
    ) -> Option<Self> {
        let next_level = level_completed.next()?;
        Some(Self {
            shop,
            available_chips,
            level_completed,
            next_level,
            next_level_cost: next_level.entry_cost(),
            moon_rocks_from_orbs,
            costs_paid,
        })
    }
}

// =============================================================================
// ROUND COMPLETED STATE
// =============================================================================

/// State when round completed successfully (player cashed out).
#[derive(Debug, Clone)]
pub struct RoundCompletedState {
    /// Level at which player cashed out
    pub cash_out_level: LevelNumber,
    /// Points cashed out
    pub points_cashed_out: u32,
    /// Moon Rocks earned from cash out
    pub moon_rocks_from_cash_out: MoonRocks,
    /// Moon Rocks earned from orbs during round
    pub moon_rocks_from_orbs: MoonRocks,
    /// Total Moon Rocks earned this round
    pub total_moon_rocks_earned: MoonRocks,
    /// Level costs paid
    pub costs_paid: u32,
    /// Net Moon Rocks for this round
    pub net_moon_rocks: i32,
    /// Stats for each level played
    pub level_stats: Vec<LevelStats>,
    /// Highest points earned in a single level
    pub best_level_points: u32,
}

impl RoundCompletedState {
    /// Calculate net Moon Rocks
    pub fn calculate_net(
        moon_rocks_from_cash_out: MoonRocks,
        moon_rocks_from_orbs: MoonRocks,
        costs_paid: u32,
    ) -> i32 {
        (moon_rocks_from_cash_out.value() + moon_rocks_from_orbs.value()) as i32
            - costs_paid as i32
    }
}

// =============================================================================
// ROUND LOST STATE
// =============================================================================

/// State when round was lost (death or bag depleted).
#[derive(Debug, Clone)]
pub struct RoundLostState {
    /// Reason for the loss
    pub reason: RoundLossReason,
    /// Level at which loss occurred
    pub loss_level: LevelNumber,
    /// Points lost
    pub points_lost: u32,
    /// Level costs paid before loss
    pub costs_paid: u32,
    /// Moon Rocks earned from orbs (still count even on loss)
    pub moon_rocks_from_orbs: MoonRocks,
    /// Net Moon Rocks (negative because of costs paid with no cash out)
    pub net_moon_rocks: i32,
    /// Stats for levels played before loss
    pub level_stats: Vec<LevelStats>,
}

/// Reason for losing a round
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundLossReason {
    /// Player died (health reached 0)
    Death { fatal_damage: u8 },
    /// Bag was depleted before reaching milestone
    BagDepleted { points_short: u32 },
}

// =============================================================================
// FORCED CASH OUT STATE
// =============================================================================

/// State when round ended due to insufficient funds.
/// Player couldn't afford next level cost, so was forced to cash out.
#[derive(Debug, Clone)]
pub struct ForcedCashOutState {
    /// Level at which forced cash out occurred
    pub cash_out_level: LevelNumber,
    /// Points at forced cash out
    pub points_cashed_out: u32,
    /// Moon Rocks earned from cash out
    pub moon_rocks_from_cash_out: MoonRocks,
    /// Moon Rocks earned from orbs
    pub moon_rocks_from_orbs: MoonRocks,
    /// Total Moon Rocks earned
    pub total_moon_rocks_earned: MoonRocks,
    /// Costs paid before forced cash out
    pub costs_paid: u32,
    /// Net Moon Rocks
    pub net_moon_rocks: i32,
    /// Level stats
    pub level_stats: Vec<LevelStats>,
    /// The next level cost that couldn't be afforded
    pub unaffordable_cost: u32,
}

// =============================================================================
// ROUND OUTCOME
// =============================================================================

/// Summary of how a round ended.
#[derive(Debug, Clone, PartialEq)]
pub enum RoundOutcome {
    /// Player cashed out voluntarily
    CashedOut {
        level: LevelNumber,
        moon_rocks_earned: MoonRocks,
        net: i32,
    },
    /// Player was forced to cash out (couldn't afford next level)
    ForcedCashOut {
        level: LevelNumber,
        moon_rocks_earned: MoonRocks,
        net: i32,
    },
    /// Player lost the round
    Lost {
        level: LevelNumber,
        reason: RoundLossReason,
        net: i32,
    },
}

impl RoundOutcome {
    /// Get the net Moon Rocks for this outcome
    pub fn net_moon_rocks(&self) -> i32 {
        match self {
            RoundOutcome::CashedOut { net, .. }
            | RoundOutcome::ForcedCashOut { net, .. }
            | RoundOutcome::Lost { net, .. } => *net,
        }
    }

    /// Check if the outcome was successful (earned Moon Rocks)
    pub fn is_successful(&self) -> bool {
        matches!(self, RoundOutcome::CashedOut { .. } | RoundOutcome::ForcedCashOut { .. })
    }
}

// =============================================================================
// ROUND STATS - Statistics for leaderboard
// =============================================================================

/// Statistics tracked for a round.
#[derive(Debug, Clone, Default)]
pub struct RoundStats {
    /// Net Moon Rocks earned (for leaderboard tiebreaker 1)
    pub net_moon_rocks: i32,
    /// Best single-level points (for leaderboard tiebreaker 2)
    pub best_level_points: u32,
    /// Highest level reached
    pub highest_level: u8,
    /// Total points earned across all levels
    pub total_points: u32,
    /// Total orbs drawn
    pub total_orbs_drawn: u32,
    /// Bombs survived
    pub bombs_survived: u32,
    /// Shop purchases made
    pub shop_purchases: u32,
}

impl RoundStats {
    /// Create new round stats
    pub fn new() -> Self {
        Self::default()
    }

    /// Update stats after a level
    pub fn record_level(&mut self, level: LevelNumber, points: u32, stats: &LevelStats) {
        if points > self.best_level_points {
            self.best_level_points = points;
        }
        if level.value() > self.highest_level {
            self.highest_level = level.value();
        }
        self.total_points += points;
        self.total_orbs_drawn += stats.orbs_drawn;
        self.bombs_survived += stats.bombs_drawn;
    }

    /// Record a shop purchase
    pub fn record_purchase(&mut self) {
        self.shop_purchases += 1;
    }
}

// =============================================================================
// COMPLETE ROUND STATE
// =============================================================================

/// Complete state for a round, including metadata.
#[derive(Debug, Clone)]
pub struct RoundState {
    /// Current round number
    pub round_number: RoundNumber,
    /// Current phase
    pub phase: RoundPhase,
    /// Statistics for this round
    pub stats: RoundStats,
    /// Orbs purchased during this round (accumulated)
    pub purchased_orbs: PurchasedOrbs,
    /// Shop state (price scaling)
    pub shop_state: ShopState,
    /// Level outcomes for completed levels
    pub level_history: Vec<LevelOutcome>,
}

impl RoundState {
    /// Create a new round state
    pub fn new(round_number: RoundNumber, available_moon_rocks: MoonRocks) -> Self {
        Self {
            round_number,
            phase: RoundPhase::AwaitingStart(AwaitingStartState::new(available_moon_rocks)),
            stats: RoundStats::new(),
            purchased_orbs: PurchasedOrbs::new(),
            shop_state: ShopState::new(),
            level_history: Vec::new(),
        }
    }

    /// Check if the round is complete
    pub fn is_complete(&self) -> bool {
        self.phase.is_ended()
    }

    /// Get the outcome if complete
    pub fn outcome(&self) -> Option<RoundOutcome> {
        match &self.phase {
            RoundPhase::Completed(s) => Some(RoundOutcome::CashedOut {
                level: s.cash_out_level,
                moon_rocks_earned: s.total_moon_rocks_earned,
                net: s.net_moon_rocks,
            }),
            RoundPhase::ForcedCashOut(s) => Some(RoundOutcome::ForcedCashOut {
                level: s.cash_out_level,
                moon_rocks_earned: s.total_moon_rocks_earned,
                net: s.net_moon_rocks,
            }),
            RoundPhase::Lost(s) => Some(RoundOutcome::Lost {
                level: s.loss_level,
                reason: s.reason,
                net: s.net_moon_rocks,
            }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_round_number_validation() {
        assert!(RoundNumber::new(1).is_some());
        assert!(RoundNumber::new(5).is_some());
        assert!(RoundNumber::new(0).is_none());
        assert!(RoundNumber::new(6).is_none());
    }

    #[test]
    fn test_round_number_next() {
        let r1 = RoundNumber::one();
        let r2 = r1.next().unwrap();
        assert_eq!(r2.value(), 2);

        let r5 = RoundNumber::new(5).unwrap();
        assert!(r5.next().is_none());
    }

    #[test]
    fn test_net_calculation() {
        // Round: paid 17 MR, earned 120 from cash out + 15 from orbs = 118 net
        let net = RoundCompletedState::calculate_net(
            MoonRocks::new(120),
            MoonRocks::new(15),
            17,
        );
        assert_eq!(net, 118);
    }
}
