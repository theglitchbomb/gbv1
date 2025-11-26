//! Game screens module.
//!
//! Each screen is a separate module with its own setup and update systems.

mod between_rounds;
mod game_over;
mod main_menu;
mod milestone;
mod playing;
mod shop;

use bevy::prelude::*;

use crate::core_bridge::GameScreen;
use crate::ui::widgets::{button_interaction_system, despawn_screen};

/// Plugin that sets up all UI screens
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app
            // Common UI systems
            .add_systems(Update, button_interaction_system)
            // Main Menu
            .add_systems(OnEnter(GameScreen::MainMenu), main_menu::setup)
            .add_systems(OnExit(GameScreen::MainMenu), despawn_screen)
            .add_systems(
                Update,
                main_menu::handle_buttons.run_if(in_state(GameScreen::MainMenu)),
            )
            // Playing
            .add_systems(OnEnter(GameScreen::Playing), playing::setup)
            .add_systems(OnExit(GameScreen::Playing), despawn_screen)
            .add_systems(
                Update,
                (playing::update_display, playing::handle_input)
                    .run_if(in_state(GameScreen::Playing)),
            )
            // Milestone Decision
            .add_systems(OnEnter(GameScreen::MilestoneDecision), milestone::setup)
            .add_systems(OnExit(GameScreen::MilestoneDecision), despawn_screen)
            .add_systems(
                Update,
                milestone::handle_buttons.run_if(in_state(GameScreen::MilestoneDecision)),
            )
            // Shopping
            .add_systems(OnEnter(GameScreen::Shopping), shop::setup)
            .add_systems(OnExit(GameScreen::Shopping), despawn_screen)
            .add_systems(
                Update,
                (shop::handle_buttons, shop::update_display).run_if(in_state(GameScreen::Shopping)),
            )
            // Between Rounds
            .add_systems(OnEnter(GameScreen::BetweenRounds), between_rounds::setup)
            .add_systems(OnExit(GameScreen::BetweenRounds), despawn_screen)
            .add_systems(
                Update,
                between_rounds::handle_buttons.run_if(in_state(GameScreen::BetweenRounds)),
            )
            // Game Over
            .add_systems(OnEnter(GameScreen::GameOver), game_over::setup)
            .add_systems(OnExit(GameScreen::GameOver), despawn_screen)
            .add_systems(
                Update,
                game_over::handle_buttons.run_if(in_state(GameScreen::GameOver)),
            )
            // Level Lost (brief transition screen)
            .add_systems(OnEnter(GameScreen::LevelLost), playing::setup_level_lost)
            .add_systems(OnExit(GameScreen::LevelLost), despawn_screen)
            .add_systems(
                Update,
                playing::handle_level_lost.run_if(in_state(GameScreen::LevelLost)),
            );
    }
}
