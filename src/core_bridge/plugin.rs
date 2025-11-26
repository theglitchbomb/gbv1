//! The main plugin that sets up the core game bridge.

use bevy::prelude::*;

use super::events::{GameActionFailed, GameEffectEvent, ResetGame, SendGameAction};
use super::game_screen::GameScreen;
use super::resources::CoreGame;
use super::systems::{
    handle_reset_game, process_game_actions, sync_game_screen_state, CoreGameSet,
};

/// Plugin that integrates the Glitch Bomb core library with Bevy.
///
/// # What it provides
///
/// - `CoreGame` resource for accessing game state
/// - `SendGameAction` event for sending actions
/// - `GameEffectEvent` for responding to game effects
/// - `GameScreen` state for screen management
/// - Action processing and state sync systems
pub struct CoreBridgePlugin;

impl Plugin for CoreBridgePlugin {
    fn build(&self, app: &mut App) {
        app
            // Resources
            .init_resource::<CoreGame>()
            // Messages (events)
            .add_message::<SendGameAction>()
            .add_message::<GameEffectEvent>()
            .add_message::<GameActionFailed>()
            .add_message::<ResetGame>()
            // States
            .init_state::<GameScreen>()
            // System sets for ordering
            .configure_sets(
                Update,
                (
                    CoreGameSet::ProcessActions,
                    CoreGameSet::SyncState.after(CoreGameSet::ProcessActions),
                    CoreGameSet::ProcessEffects.after(CoreGameSet::SyncState),
                ),
            )
            // Core systems
            .add_systems(
                Update,
                (
                    process_game_actions.in_set(CoreGameSet::ProcessActions),
                    handle_reset_game.in_set(CoreGameSet::ProcessActions),
                    sync_game_screen_state.in_set(CoreGameSet::SyncState),
                ),
            );
    }
}
