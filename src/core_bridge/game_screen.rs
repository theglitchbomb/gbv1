//! Bevy States that map to game phases.
//!
//! Use these states for screen management (OnEnter, OnExit, run conditions).

use bevy::prelude::*;
use glitch_bomb::game::GamePhase;
use glitch_bomb::level::LevelPhase;
use glitch_bomb::round::RoundPhase;

/// High-level screen state derived from game phase.
///
/// This provides a simpler abstraction than the full GamePhase hierarchy
/// for managing Bevy UI screens.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameScreen {
    /// Main menu / game not started
    #[default]
    MainMenu,

    /// Actively playing a level (drawing orbs)
    Playing,

    /// At milestone decision point (cash out or continue)
    MilestoneDecision,

    /// Shopping between levels
    Shopping,

    /// Between rounds (round summary, start next round)
    BetweenRounds,

    /// Game over (completed all rounds or bankrupt)
    GameOver,

    /// Level lost (death or bag depleted) - brief state before round end
    LevelLost,
}

impl GameScreen {
    /// Derive the screen state from the current game phase.
    pub fn from_game_phase(phase: &GamePhase) -> Self {
        match phase {
            GamePhase::Ready => GameScreen::MainMenu,

            GamePhase::RoundInProgress(rip) => match &rip.round_state.phase {
                RoundPhase::AwaitingStart(_) => GameScreen::Playing,
                RoundPhase::PlayingLevel(pls) => match &pls.level_state.phase {
                    LevelPhase::Drawing(_) => GameScreen::Playing,
                    LevelPhase::MilestoneReached(_) => GameScreen::MilestoneDecision,
                    LevelPhase::Dead(_) => GameScreen::LevelLost,
                    LevelPhase::BagDepleted(_) => GameScreen::LevelLost,
                },
                RoundPhase::Shopping(_) => GameScreen::Shopping,
                RoundPhase::Completed(_) => GameScreen::BetweenRounds,
                RoundPhase::Lost(_) => GameScreen::LevelLost,
                RoundPhase::ForcedCashOut(_) => GameScreen::BetweenRounds,
            },

            GamePhase::BetweenRounds(_) => GameScreen::BetweenRounds,
            GamePhase::GameOver(_) => GameScreen::GameOver,
            GamePhase::Bankrupt(_) => GameScreen::GameOver,
        }
    }

    /// Check if this is an "active gameplay" screen
    pub fn is_gameplay(&self) -> bool {
        matches!(self, GameScreen::Playing | GameScreen::MilestoneDecision)
    }

    /// Check if input should be accepted for game actions
    pub fn accepts_input(&self) -> bool {
        matches!(
            self,
            GameScreen::MainMenu
                | GameScreen::Playing
                | GameScreen::MilestoneDecision
                | GameScreen::Shopping
                | GameScreen::BetweenRounds
                | GameScreen::GameOver
        )
    }
}
