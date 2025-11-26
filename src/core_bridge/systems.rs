//! Core systems for processing game actions and syncing state.

use bevy::ecs::message::{MessageReader, MessageWriter};
use bevy::prelude::*;

use super::events::{GameActionFailed, GameEffectEvent, ResetGame, SendGameAction};
use super::game_screen::GameScreen;
use super::resources::CoreGame;

/// System set for game action processing.
/// Use this for ordering constraints with your systems.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CoreGameSet {
    /// Actions are processed (state changes happen here)
    ProcessActions,
    /// State is synced to Bevy states
    SyncState,
    /// Effects are processed (animations, sounds, etc.)
    ProcessEffects,
}

/// System that processes queued game actions.
///
/// This is the central dispatch point - all game actions flow through here.
pub fn process_game_actions(
    mut game: ResMut<CoreGame>,
    mut action_reader: MessageReader<SendGameAction>,
    mut effect_writer: MessageWriter<GameEffectEvent>,
    mut error_writer: MessageWriter<GameActionFailed>,
) {
    for SendGameAction(action) in action_reader.read() {
        match game.apply_action(action.clone()) {
            Ok(effects) => {
                // Emit each effect as an event for other systems to handle
                for effect in effects {
                    effect_writer.write(GameEffectEvent::new(effect));
                }
            }
            Err(e) => {
                // Emit error event for UI feedback
                error_writer.write(GameActionFailed::new(action.clone(), format!("{:?}", e)));

                // Log for debugging
                warn!("Game action failed: {:?} - {:?}", action, e);
            }
        }
    }
}

/// System that syncs Bevy's GameScreen state with the core game phase.
pub fn sync_game_screen_state(
    game: Res<CoreGame>,
    current_screen: Res<State<GameScreen>>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    let target_screen = GameScreen::from_game_phase(game.phase());

    if *current_screen.get() != target_screen {
        info!(
            "Screen transition: {:?} -> {:?}",
            current_screen.get(),
            target_screen
        );
        next_screen.set(target_screen);
    }
}

/// System that handles game reset requests
pub fn handle_reset_game(
    mut game: ResMut<CoreGame>,
    mut reset_reader: MessageReader<ResetGame>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    for _ in reset_reader.read() {
        info!("Resetting game...");
        game.reset();
        next_screen.set(GameScreen::MainMenu);
    }
}

/// System that logs game effects (useful for debugging).
#[allow(dead_code)]
pub fn log_game_effects(mut effect_reader: MessageReader<GameEffectEvent>) {
    for GameEffectEvent(effect) in effect_reader.read() {
        info!("Game Effect: {:?}", effect);
    }
}
