# Bevy Frontend Integration Plan

## Overview

This document describes how to integrate the Glitch Bomb core library with a Bevy application using the **Single Resource Pattern**. This approach keeps all game logic in the core library while using Bevy's ECS solely for rendering, input handling, and visual effects.

### Why This Pattern?

The core library already implements a clean **Elm-style state machine** architecture:
- States are immutable data structures
- Actions are commands that trigger transitions  
- Transition functions are pure: `(State, Action) -> (State, Effects)`

This design is ideal for Bevy integration because:
1. **No duplication** - Game state lives in one place (the Resource)
2. **Testability preserved** - Core logic remains independently testable
3. **Clear boundaries** - Bevy handles presentation, core handles logic
4. **Effects drive visuals** - `GameEffect` enum provides hooks for animations/sounds

---

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────┐
│                         Bevy Application                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌─────────────────┐    ┌─────────────────┐                    │
│  │  Input Systems  │    │  UI Systems     │                    │
│  │  (keyboard,     │    │  (render state, │                    │
│  │   mouse, etc.)  │    │   update text)  │                    │
│  └────────┬────────┘    └────────▲────────┘                    │
│           │                      │                              │
│           │ EventWriter          │ Res<CoreGame>                │
│           │ <SendGameAction>     │ (read-only)                  │
│           ▼                      │                              │
│  ┌─────────────────────────────────────────────────────┐       │
│  │              Core Bridge Plugin                      │       │
│  │  ┌───────────────────────────────────────────────┐  │       │
│  │  │  process_game_actions() System                │  │       │
│  │  │  - Reads SendGameAction events                │  │       │
│  │  │  - Calls controller.apply_action()            │  │       │
│  │  │  - Emits GameEffectEvent for each effect      │  │       │
│  │  └───────────────────────────────────────────────┘  │       │
│  │                        │                            │       │
│  │                        ▼                            │       │
│  │  ┌───────────────────────────────────────────────┐  │       │
│  │  │  ResMut<CoreGame>                             │  │       │
│  │  │  - controller: GameController                 │  │       │
│  │  │  - action_history: Vec<GameAction> (optional) │  │       │
│  │  └───────────────────────────────────────────────┘  │       │
│  │                        │                            │       │
│  │                        ▼                            │       │
│  │  ┌───────────────────────────────────────────────┐  │       │
│  │  │  sync_game_screen_state() System              │  │       │
│  │  │  - Maps GamePhase -> Bevy States              │  │       │
│  │  └───────────────────────────────────────────────┘  │       │
│  └─────────────────────────────────────────────────────┘       │
│           │                                                     │
│           │ EventWriter<GameEffectEvent>                       │
│           ▼                                                     │
│  ┌─────────────────┐    ┌─────────────────┐                    │
│  │ Animation       │    │  Audio          │                    │
│  │ Systems         │    │  Systems        │                    │
│  └─────────────────┘    └─────────────────┘                    │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              │ Uses (library dependency)
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                    glitch_bomb (core library)                   │
│  - GameController / GameState                                   │
│  - GameAction, RoundAction, LevelAction                         │
│  - GameEffect, RoundEffect, LevelEffect                         │
│  - Pure state machine transitions                               │
└─────────────────────────────────────────────────────────────────┘
```

---

## Project Setup

### Directory Structure

```
glitch_bomb_bevy/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── lib.rs                    # Optional: if you want to expose as library
│   └── core_bridge/
│       ├── mod.rs
│       ├── plugin.rs             # CoreBridgePlugin
│       ├── resources.rs          # CoreGame resource
│       ├── events.rs             # Action/Effect events
│       ├── systems.rs            # Action dispatch, state sync
│       └── game_screen_state.rs  # Bevy States mapping
```

### Cargo.toml

```toml
[package]
name = "glitch_bomb_bevy"
version = "0.1.0"
edition = "2021"

[dependencies]
bevy = "0.14"
glitch_bomb = { path = "../gbv1" }  # Adjust path to your core library

# Optional but recommended
# bevy_egui = "0.28"  # For debug UI during development
```

---

## Core Bridge Implementation

### Module Declaration (`src/core_bridge/mod.rs`)

```rust
//! Bridge between Bevy and the Glitch Bomb core library.
//!
//! This module provides:
//! - `CoreGame` resource containing the game state machine
//! - Events for sending actions and receiving effects
//! - Systems for processing actions and syncing Bevy state
//! - `GameScreen` states that map to game phases

mod plugin;
mod resources;
mod events;
mod systems;
mod game_screen_state;

pub use plugin::CoreBridgePlugin;
pub use resources::CoreGame;
pub use events::{SendGameAction, GameEffectEvent};
pub use game_screen_state::GameScreen;

// Re-export commonly used types from the core library for convenience
pub use glitch_bomb::{
    GameAction, GameState,
    RoundAction, LevelAction,
    game::{GameEffect, GamePhase},
    round::{RoundEffect, RoundPhase, RoundNumber},
    level::{LevelEffect, LevelPhase, LevelNumber},
};
```

### Resource Definition (`src/core_bridge/resources.rs`)

```rust
//! Core game resource that wraps the game state machine.

use bevy::prelude::*;
use glitch_bomb::{GameController, GameState, GameAction};
use glitch_bomb::game::{GamePhase, GameEffect, FullGameSummary, get_full_summary};
use glitch_bomb::round::{RoundPhase, RoundState, RoundSummary};
use glitch_bomb::level::{LevelPhase, LevelState, LevelSummary};
use glitch_bomb::currency::{MoonRocks, GlitchChips, Points, Health, Multiplier};
use glitch_bomb::orb::OrbBag;

/// Primary resource containing the game state machine.
/// 
/// All game logic flows through this resource:
/// - Send actions via `SendGameAction` events
/// - Read state via `Res<CoreGame>` in any system
/// - Effects are emitted as `GameEffectEvent` after actions
#[derive(Resource)]
pub struct CoreGame {
    /// The game controller from the core library
    controller: GameController,
    
    /// History of actions taken (useful for replay/debugging)
    /// Set to None to disable history tracking
    action_history: Option<Vec<GameAction>>,
}

impl Default for CoreGame {
    fn default() -> Self {
        Self::new()
    }
}

impl CoreGame {
    /// Create a new game instance
    pub fn new() -> Self {
        Self {
            controller: GameController::new(),
            action_history: Some(Vec::new()),
        }
    }
    
    /// Create without action history tracking (slightly more efficient)
    pub fn new_without_history() -> Self {
        Self {
            controller: GameController::new(),
            action_history: None,
        }
    }
    
    /// Reset to a fresh game state
    pub fn reset(&mut self) {
        self.controller = GameController::new();
        if let Some(history) = &mut self.action_history {
            history.clear();
        }
    }
    
    // =========================================================================
    // State Access - Primary Interface
    // =========================================================================
    
    /// Get a reference to the underlying GameState
    pub fn state(&self) -> &GameState {
        self.controller.state()
    }
    
    /// Get the current game phase
    pub fn phase(&self) -> &GamePhase {
        &self.state().phase
    }
    
    /// Get a full summary of the current state (useful for UI)
    pub fn full_summary(&self) -> FullGameSummary {
        get_full_summary(self.state())
    }
    
    /// Get available actions for current state
    pub fn available_actions(&self) -> Vec<GameAction> {
        self.controller.available_actions()
    }
    
    // =========================================================================
    // Currency/Score Access
    // =========================================================================
    
    /// Get current Moon Rocks (primary currency/score)
    pub fn moon_rocks(&self) -> MoonRocks {
        self.state().moon_rocks
    }
    
    /// Get current Moon Rocks as u32
    pub fn moon_rocks_value(&self) -> u32 {
        self.state().moon_rocks.value()
    }
    
    // =========================================================================
    // Phase Queries
    // =========================================================================
    
    /// Check if game is in Ready phase (not started)
    pub fn is_ready(&self) -> bool {
        matches!(self.phase(), GamePhase::Ready)
    }
    
    /// Check if game is actively being played
    pub fn is_in_progress(&self) -> bool {
        self.phase().is_in_progress()
    }
    
    /// Check if game has ended
    pub fn is_ended(&self) -> bool {
        self.phase().is_ended()
    }
    
    /// Check if currently in a round
    pub fn is_in_round(&self) -> bool {
        matches!(self.phase(), GamePhase::RoundInProgress(_))
    }
    
    /// Check if between rounds
    pub fn is_between_rounds(&self) -> bool {
        matches!(self.phase(), GamePhase::BetweenRounds(_))
    }
    
    // =========================================================================
    // Round State Access
    // =========================================================================
    
    /// Get current round state (if in a round)
    pub fn round_state(&self) -> Option<&RoundState> {
        match self.phase() {
            GamePhase::RoundInProgress(rip) => Some(&rip.round_state),
            _ => None,
        }
    }
    
    /// Get current round number (if in a round)
    pub fn current_round(&self) -> Option<RoundNumber> {
        self.state().current_round()
    }
    
    /// Get current round phase (if in a round)
    pub fn round_phase(&self) -> Option<&RoundPhase> {
        self.round_state().map(|rs| &rs.phase)
    }
    
    /// Check if currently shopping
    pub fn is_shopping(&self) -> bool {
        matches!(self.round_phase(), Some(RoundPhase::Shopping(_)))
    }
    
    /// Check if currently playing a level
    pub fn is_playing_level(&self) -> bool {
        matches!(self.round_phase(), Some(RoundPhase::PlayingLevel(_)))
    }
    
    // =========================================================================
    // Level State Access
    // =========================================================================
    
    /// Get current level state (if playing a level)
    pub fn level_state(&self) -> Option<&LevelState> {
        match self.round_phase()? {
            RoundPhase::PlayingLevel(pls) => Some(&pls.level_state),
            _ => None,
        }
    }
    
    /// Get current level number (if playing a level)
    pub fn current_level(&self) -> Option<LevelNumber> {
        self.level_state().map(|ls| ls.level_number)
    }
    
    /// Get current level phase (if playing a level)
    pub fn level_phase(&self) -> Option<&LevelPhase> {
        self.level_state().map(|ls| &ls.phase)
    }
    
    /// Check if currently drawing orbs
    pub fn is_drawing(&self) -> bool {
        matches!(self.level_phase(), Some(LevelPhase::Drawing(_)))
    }
    
    /// Check if at milestone decision point
    pub fn is_at_milestone(&self) -> bool {
        matches!(self.level_phase(), Some(LevelPhase::MilestoneReached(_)))
    }
    
    // =========================================================================
    // Drawing State Access (when actively drawing orbs)
    // =========================================================================
    
    /// Get current points (if in a level)
    pub fn current_points(&self) -> Option<Points> {
        self.level_phase().map(|lp| lp.current_points())
    }
    
    /// Get current points as u32 (if in a level)
    pub fn current_points_value(&self) -> Option<u32> {
        self.current_points().map(|p| p.value())
    }
    
    /// Get current health (if drawing)
    pub fn current_health(&self) -> Option<Health> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(ds.health),
            LevelPhase::MilestoneReached(ms) => Some(ms.final_health),
            _ => None,
        }
    }
    
    /// Get current multiplier (if drawing)
    pub fn current_multiplier(&self) -> Option<Multiplier> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(ds.multiplier),
            LevelPhase::MilestoneReached(ms) => Some(ms.final_multiplier),
            _ => None,
        }
    }
    
    /// Get current orb bag (if drawing)
    pub fn current_bag(&self) -> Option<&OrbBag> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(&ds.bag),
            LevelPhase::MilestoneReached(ms) => Some(&ms.remaining_bag),
            _ => None,
        }
    }
    
    /// Get orbs remaining in bag
    pub fn orbs_remaining(&self) -> Option<usize> {
        self.current_bag().map(|b| b.len())
    }
    
    /// Get current milestone target (if in a level)
    pub fn current_milestone(&self) -> Option<u32> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(ds.milestone),
            LevelPhase::MilestoneReached(ms) => Some(ms.milestone),
            _ => None,
        }
    }
    
    /// Get points still needed to reach milestone
    pub fn points_needed(&self) -> Option<u32> {
        match self.level_phase()? {
            LevelPhase::Drawing(ds) => Some(ds.points_needed()),
            LevelPhase::MilestoneReached(_) => Some(0),
            _ => None,
        }
    }
    
    // =========================================================================
    // Shopping State Access
    // =========================================================================
    
    /// Get current Glitch Chips available for shopping
    pub fn shopping_chips(&self) -> Option<GlitchChips> {
        match self.round_phase()? {
            RoundPhase::Shopping(ss) => Some(ss.available_chips),
            _ => None,
        }
    }
    
    /// Get next level cost (if shopping)
    pub fn next_level_cost(&self) -> Option<u32> {
        match self.round_phase()? {
            RoundPhase::Shopping(ss) => Some(ss.next_level_cost),
            _ => None,
        }
    }
    
    // =========================================================================
    // Internal Methods (used by systems)
    // =========================================================================
    
    /// Apply an action and return the effects.
    /// This is called by the action processing system.
    pub(crate) fn apply_action(&mut self, action: GameAction) -> Result<Vec<GameEffect>, glitch_bomb::game::GameActionError> {
        // Record action in history
        if let Some(history) = &mut self.action_history {
            history.push(action.clone());
        }
        
        // Apply to controller
        let result = glitch_bomb::game::apply_action(
            self.controller.state().clone(),
            action,
        )?;
        
        // Update internal state
        // Note: GameController doesn't expose direct state setting,
        // so we need to work around this. For now, we'll store the state directly.
        self.controller = GameController::from_state(result.new_state);
        
        Ok(result.effects)
    }
    
    /// Get action history (if tracking enabled)
    pub fn action_history(&self) -> Option<&[GameAction]> {
        self.action_history.as_ref().map(|h| h.as_slice())
    }
}

// Extension trait for GameController to allow construction from state
// This would ideally be added to the core library
trait GameControllerExt {
    fn from_state(state: GameState) -> GameController;
}

impl GameControllerExt for GameController {
    fn from_state(state: GameState) -> GameController {
        // NOTE: The core library's GameController doesn't expose this.
        // You have two options:
        // 1. Add a `from_state` constructor to GameController in the core library
        // 2. Store GameState directly instead of GameController
        //
        // For now, this is a placeholder that won't compile.
        // See the "Required Core Library Changes" section below.
        todo!("Add GameController::from_state to core library")
    }
}
```

### Events (`src/core_bridge/events.rs`)

```rust
//! Events for communicating between Bevy systems and the game state machine.

use bevy::prelude::*;
use glitch_bomb::GameAction;
use glitch_bomb::game::GameEffect;

/// Event sent to request a game action be processed.
/// 
/// # Example
/// ```rust,ignore
/// fn handle_draw_button(
///     mut action_writer: EventWriter<SendGameAction>,
///     // ... button query
/// ) {
///     if button_pressed {
///         action_writer.send(SendGameAction(GameAction::RoundAction(
///             RoundAction::LevelAction(LevelAction::DrawOrb)
///         )));
///     }
/// }
/// ```
#[derive(Event, Debug, Clone)]
pub struct SendGameAction(pub GameAction);

impl SendGameAction {
    pub fn new(action: GameAction) -> Self {
        Self(action)
    }
}

// Convenience constructors for common actions
impl SendGameAction {
    /// Start a new game
    pub fn start_game() -> Self {
        Self(GameAction::StartGame)
    }
    
    /// Start the next round
    pub fn start_next_round() -> Self {
        Self(GameAction::StartNextRound)
    }
    
    /// Quit the current game
    pub fn quit() -> Self {
        Self(GameAction::Quit)
    }
    
    /// Draw an orb (when playing a level)
    pub fn draw_orb() -> Self {
        use glitch_bomb::{RoundAction, LevelAction};
        Self(GameAction::RoundAction(RoundAction::LevelAction(LevelAction::DrawOrb)))
    }
    
    /// Cash out at milestone
    pub fn cash_out() -> Self {
        use glitch_bomb::{RoundAction, LevelAction};
        Self(GameAction::RoundAction(RoundAction::LevelAction(LevelAction::CashOut)))
    }
    
    /// Continue to next level at milestone
    pub fn continue_level() -> Self {
        use glitch_bomb::{RoundAction, LevelAction};
        Self(GameAction::RoundAction(RoundAction::LevelAction(LevelAction::Continue)))
    }
    
    /// Exit the shop
    pub fn exit_shop() -> Self {
        use glitch_bomb::RoundAction;
        Self(GameAction::RoundAction(RoundAction::ExitShop))
    }
    
    /// Purchase a shop item
    pub fn purchase_item(item_id: glitch_bomb::shop::ShopItemId) -> Self {
        use glitch_bomb::RoundAction;
        Self(GameAction::RoundAction(RoundAction::ShopPurchase(item_id)))
    }
}

/// Event emitted when a game effect occurs.
/// 
/// Subscribe to this event to trigger animations, sounds, or other responses.
/// 
/// # Example
/// ```rust,ignore
/// fn handle_effects(
///     mut effect_reader: EventReader<GameEffectEvent>,
/// ) {
///     for GameEffectEvent(effect) in effect_reader.read() {
///         match effect {
///             GameEffect::MoonRocksChanged { delta, .. } => {
///                 // Trigger floating number animation
///             }
///             _ => {}
///         }
///     }
/// }
/// ```
#[derive(Event, Debug, Clone)]
pub struct GameEffectEvent(pub GameEffect);

impl GameEffectEvent {
    pub fn new(effect: GameEffect) -> Self {
        Self(effect)
    }
    
    /// Get the inner effect
    pub fn effect(&self) -> &GameEffect {
        &self.0
    }
}

/// Event emitted when an action fails.
/// 
/// Useful for showing error feedback in the UI.
#[derive(Event, Debug, Clone)]
pub struct GameActionFailed {
    pub action: GameAction,
    pub error: String,
}

impl GameActionFailed {
    pub fn new(action: GameAction, error: impl Into<String>) -> Self {
        Self {
            action,
            error: error.into(),
        }
    }
}
```

### Systems (`src/core_bridge/systems.rs`)

```rust
//! Core systems for processing game actions and syncing state.

use bevy::prelude::*;
use super::resources::CoreGame;
use super::events::{SendGameAction, GameEffectEvent, GameActionFailed};
use super::game_screen_state::GameScreen;

/// System that processes queued game actions.
/// 
/// This is the central dispatch point - all game actions flow through here.
/// 
/// Runs in the `Update` schedule.
pub fn process_game_actions(
    mut game: ResMut<CoreGame>,
    mut action_reader: EventReader<SendGameAction>,
    mut effect_writer: EventWriter<GameEffectEvent>,
    mut error_writer: EventWriter<GameActionFailed>,
) {
    for SendGameAction(action) in action_reader.read() {
        match game.apply_action(action.clone()) {
            Ok(effects) => {
                // Emit each effect as an event for other systems to handle
                for effect in effects {
                    effect_writer.send(GameEffectEvent::new(effect));
                }
            }
            Err(e) => {
                // Emit error event for UI feedback
                error_writer.send(GameActionFailed::new(
                    action.clone(),
                    format!("{:?}", e),
                ));
                
                // Log for debugging
                warn!("Game action failed: {:?} - {:?}", action, e);
            }
        }
    }
}

/// System that syncs Bevy's GameScreen state with the core game phase.
/// 
/// This allows you to use Bevy's state system for screen management:
/// - `OnEnter(GameScreen::Playing)` to setup the playing screen
/// - `OnExit(GameScreen::Shopping)` to cleanup the shop
/// 
/// Runs in `PostUpdate` to ensure it sees the latest game state.
pub fn sync_game_screen_state(
    game: Res<CoreGame>,
    current_screen: Res<State<GameScreen>>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    let target_screen = GameScreen::from_game_phase(game.phase());
    
    if *current_screen.get() != target_screen {
        info!("Screen transition: {:?} -> {:?}", current_screen.get(), target_screen);
        next_screen.set(target_screen);
    }
}

/// System that logs game effects (useful for debugging).
/// 
/// Enable/disable via the `LogGameEffects` resource.
pub fn log_game_effects(
    mut effect_reader: EventReader<GameEffectEvent>,
    log_config: Option<Res<LogGameEffects>>,
) {
    // Only log if explicitly enabled
    let should_log = log_config.map(|c| c.0).unwrap_or(false);
    if !should_log {
        return;
    }
    
    for GameEffectEvent(effect) in effect_reader.read() {
        info!("Game Effect: {:?}", effect);
    }
}

/// Resource to enable/disable effect logging
#[derive(Resource)]
pub struct LogGameEffects(pub bool);

impl Default for LogGameEffects {
    fn default() -> Self {
        Self(cfg!(debug_assertions)) // On by default in debug builds
    }
}

// =============================================================================
// System Sets for Ordering
// =============================================================================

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
```

### Game Screen State (`src/core_bridge/game_screen_state.rs`)

```rust
//! Bevy States that map to game phases.
//!
//! Use these states for screen management (OnEnter, OnExit, run conditions).

use bevy::prelude::*;
use glitch_bomb::game::GamePhase;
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
            
            GamePhase::RoundInProgress(rip) => {
                match &rip.round_state.phase {
                    RoundPhase::AwaitingStart(_) => GameScreen::Playing,
                    RoundPhase::PlayingLevel(pls) => {
                        use glitch_bomb::level::LevelPhase;
                        match &pls.level_state.phase {
                            LevelPhase::Drawing(_) => GameScreen::Playing,
                            LevelPhase::MilestoneReached(_) => GameScreen::MilestoneDecision,
                            LevelPhase::Dead(_) => GameScreen::LevelLost,
                            LevelPhase::BagDepleted(_) => GameScreen::LevelLost,
                        }
                    }
                    RoundPhase::Shopping(_) => GameScreen::Shopping,
                    RoundPhase::Completed(_) => GameScreen::BetweenRounds,
                    RoundPhase::Lost(_) => GameScreen::LevelLost,
                    RoundPhase::ForcedCashOut(_) => GameScreen::BetweenRounds,
                }
            }
            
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
```

### Plugin (`src/core_bridge/plugin.rs`)

```rust
//! The main plugin that sets up the core game bridge.

use bevy::prelude::*;
use super::resources::CoreGame;
use super::events::{SendGameAction, GameEffectEvent, GameActionFailed};
use super::systems::{
    process_game_actions, 
    sync_game_screen_state, 
    log_game_effects,
    CoreGameSet,
    LogGameEffects,
};
use super::game_screen_state::GameScreen;

/// Plugin that integrates the Glitch Bomb core library with Bevy.
/// 
/// # What it provides
/// 
/// - `CoreGame` resource for accessing game state
/// - `SendGameAction` event for sending actions
/// - `GameEffectEvent` for responding to game effects
/// - `GameScreen` state for screen management
/// - Action processing and state sync systems
/// 
/// # Example
/// 
/// ```rust,ignore
/// use bevy::prelude::*;
/// use glitch_bomb_bevy::core_bridge::CoreBridgePlugin;
/// 
/// fn main() {
///     App::new()
///         .add_plugins(DefaultPlugins)
///         .add_plugins(CoreBridgePlugin)
///         .run();
/// }
/// ```
pub struct CoreBridgePlugin;

impl Plugin for CoreBridgePlugin {
    fn build(&self, app: &mut App) {
        app
            // Resources
            .init_resource::<CoreGame>()
            .init_resource::<LogGameEffects>()
            
            // Events
            .add_event::<SendGameAction>()
            .add_event::<GameEffectEvent>()
            .add_event::<GameActionFailed>()
            
            // States
            .init_state::<GameScreen>()
            
            // System sets for ordering
            .configure_sets(Update, (
                CoreGameSet::ProcessActions,
                CoreGameSet::SyncState.after(CoreGameSet::ProcessActions),
                CoreGameSet::ProcessEffects.after(CoreGameSet::SyncState),
            ))
            
            // Core systems
            .add_systems(Update, (
                process_game_actions.in_set(CoreGameSet::ProcessActions),
                sync_game_screen_state.in_set(CoreGameSet::SyncState),
                log_game_effects.in_set(CoreGameSet::ProcessEffects),
            ));
    }
}

/// Extension trait for App to configure core game settings.
pub trait CoreGameAppExt {
    /// Enable or disable game effect logging
    fn log_game_effects(&mut self, enabled: bool) -> &mut Self;
    
    /// Add a system that runs when entering a specific game screen
    fn add_screen_enter_system<M>(
        &mut self, 
        screen: GameScreen, 
        system: impl IntoSystemConfigs<M>,
    ) -> &mut Self;
    
    /// Add a system that runs when exiting a specific game screen
    fn add_screen_exit_system<M>(
        &mut self, 
        screen: GameScreen, 
        system: impl IntoSystemConfigs<M>,
    ) -> &mut Self;
}

impl CoreGameAppExt for App {
    fn log_game_effects(&mut self, enabled: bool) -> &mut Self {
        self.insert_resource(LogGameEffects(enabled))
    }
    
    fn add_screen_enter_system<M>(
        &mut self,
        screen: GameScreen,
        system: impl IntoSystemConfigs<M>,
    ) -> &mut Self {
        self.add_systems(OnEnter(screen), system)
    }
    
    fn add_screen_exit_system<M>(
        &mut self,
        screen: GameScreen,
        system: impl IntoSystemConfigs<M>,
    ) -> &mut Self {
        self.add_systems(OnExit(screen), system)
    }
}
```

---

## Main Application Entry Point

### `src/main.rs`

```rust
//! Glitch Bomb - Bevy Frontend
//!
//! This is the main entry point for the Bevy-based frontend.

use bevy::prelude::*;

mod core_bridge;

use core_bridge::{
    CoreBridgePlugin, 
    CoreGame, 
    SendGameAction, 
    GameEffectEvent,
    GameScreen,
};

fn main() {
    App::new()
        // Bevy defaults
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Glitch Bomb".into(),
                resolution: (1280., 720.).into(),
                ..default()
            }),
            ..default()
        }))
        
        // Core game integration
        .add_plugins(CoreBridgePlugin)
        
        // Debug: enable effect logging in debug builds
        .insert_resource(core_bridge::systems::LogGameEffects(cfg!(debug_assertions)))
        
        // Setup systems
        .add_systems(Startup, setup)
        
        // Input handling (temporary - for testing)
        .add_systems(Update, handle_keyboard_input)
        
        // Screen-specific setup (placeholder)
        .add_systems(OnEnter(GameScreen::MainMenu), setup_main_menu)
        .add_systems(OnEnter(GameScreen::Playing), setup_playing_screen)
        .add_systems(OnEnter(GameScreen::Shopping), setup_shop_screen)
        .add_systems(OnEnter(GameScreen::GameOver), setup_game_over_screen)
        
        // Debug display
        .add_systems(Update, debug_display_game_state.run_if(in_state(GameScreen::Playing)))
        
        .run();
}

fn setup(mut commands: Commands) {
    // Camera
    commands.spawn(Camera2dBundle::default());
    
    info!("Glitch Bomb initialized");
}

/// Temporary keyboard input handler for testing the integration.
/// Replace this with proper UI buttons later.
fn handle_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    game: Res<CoreGame>,
    mut action_writer: EventWriter<SendGameAction>,
) {
    // Space: Context-sensitive action
    if keyboard.just_pressed(KeyCode::Space) {
        if game.is_ready() {
            info!("Starting game...");
            action_writer.send(SendGameAction::start_game());
        } else if game.is_drawing() {
            info!("Drawing orb...");
            action_writer.send(SendGameAction::draw_orb());
        } else if game.is_at_milestone() {
            info!("Continuing to next level...");
            action_writer.send(SendGameAction::continue_level());
        } else if game.is_shopping() {
            info!("Exiting shop...");
            action_writer.send(SendGameAction::exit_shop());
        } else if game.is_between_rounds() {
            info!("Starting next round...");
            action_writer.send(SendGameAction::start_next_round());
        } else if game.is_ended() {
            info!("Game is over. Press R to restart.");
        }
    }
    
    // C: Cash out (at milestone)
    if keyboard.just_pressed(KeyCode::KeyC) && game.is_at_milestone() {
        info!("Cashing out...");
        action_writer.send(SendGameAction::cash_out());
    }
    
    // Q: Quit game
    if keyboard.just_pressed(KeyCode::KeyQ) && game.is_in_progress() {
        info!("Quitting game...");
        action_writer.send(SendGameAction::quit());
    }
    
    // R: Restart (when game over)
    if keyboard.just_pressed(KeyCode::KeyR) && game.is_ended() {
        // Note: This requires a way to reset the game.
        // You might want to add a ResetGame event.
        info!("Restart not yet implemented - restart the application");
    }
}

/// Debug system that prints game state to console.
fn debug_display_game_state(
    game: Res<CoreGame>,
    mut last_points: Local<Option<u32>>,
) {
    let points = game.current_points_value();
    
    // Only print when points change
    if points != *last_points {
        *last_points = points;
        
        if let Some(p) = points {
            info!(
                "Points: {} / {} | Health: {:?} | Orbs: {:?} | Moon Rocks: {}",
                p,
                game.current_milestone().unwrap_or(0),
                game.current_health().map(|h| h.value()),
                game.orbs_remaining(),
                game.moon_rocks_value(),
            );
        }
    }
}

// =============================================================================
// Screen Setup Functions (Placeholders)
// =============================================================================

fn setup_main_menu(game: Res<CoreGame>) {
    info!("=== MAIN MENU ===");
    info!("Moon Rocks: {}", game.moon_rocks_value());
    info!("Press SPACE to start");
}

fn setup_playing_screen(game: Res<CoreGame>) {
    info!("=== PLAYING ===");
    info!("Round: {:?}", game.current_round());
    info!("Level: {:?}", game.current_level());
    info!("Press SPACE to draw orbs");
}

fn setup_shop_screen(game: Res<CoreGame>) {
    info!("=== SHOP ===");
    info!("Chips available: {:?}", game.shopping_chips());
    info!("Press SPACE to exit shop");
}

fn setup_game_over_screen(game: Res<CoreGame>) {
    info!("=== GAME OVER ===");
    info!("Final Moon Rocks: {}", game.moon_rocks_value());
    info!("Press R to restart (not yet implemented)");
}
```

---

## Required Core Library Changes

The integration code above assumes one small addition to the core library:

### Add to `src/lib.rs` (in the core library)

```rust
impl GameController {
    /// Create a GameController from an existing GameState.
    /// Useful for restoring state or integrating with external frameworks.
    pub fn from_state(state: GameState) -> Self {
        Self { state }
    }
}
```

Alternatively, you can modify the `CoreGame` resource to store `GameState` directly instead of `GameController`:

```rust
#[derive(Resource)]
pub struct CoreGame {
    state: GameState,
    action_history: Option<Vec<GameAction>>,
}

impl CoreGame {
    pub fn apply_action(&mut self, action: GameAction) -> Result<Vec<GameEffect>, GameActionError> {
        let result = glitch_bomb::game::apply_action(self.state.clone(), action)?;
        self.state = result.new_state;
        Ok(result.effects)
    }
}
```

---

## Usage Patterns

### Reading Game State in Systems

```rust
fn my_ui_system(game: Res<CoreGame>) {
    // High-level queries
    let moon_rocks = game.moon_rocks_value();
    let is_playing = game.is_playing_level();
    
    // Nested state access
    if let Some(health) = game.current_health() {
        println!("Health: {}", health.value());
    }
    
    // Full summary for complex UIs
    let summary = game.full_summary();
    if let Some(level_summary) = summary.level_summary {
        println!("Points: {} / {}", level_summary.points, level_summary.milestone);
    }
}
```

### Sending Actions

```rust
fn handle_button_click(
    mut action_writer: EventWriter<SendGameAction>,
    // ... button interaction query
) {
    // Use convenience constructors
    action_writer.send(SendGameAction::draw_orb());
    
    // Or construct manually for full control
    action_writer.send(SendGameAction::new(
        GameAction::RoundAction(RoundAction::ShopPurchase(item_id))
    ));
}
```

### Responding to Effects

```rust
fn handle_moon_rocks_change(
    mut effect_reader: EventReader<GameEffectEvent>,
    mut commands: Commands,
) {
    for GameEffectEvent(effect) in effect_reader.read() {
        if let GameEffect::MoonRocksChanged { old_value, new_value, delta } = effect {
            // Spawn floating number animation
            // Play sound effect
            // Update UI
        }
    }
}
```

### Screen-Specific Systems

```rust
fn main() {
    App::new()
        // ...
        
        // Setup/teardown for each screen
        .add_systems(OnEnter(GameScreen::Playing), spawn_game_ui)
        .add_systems(OnExit(GameScreen::Playing), despawn_game_ui)
        
        // Systems that only run on specific screens
        .add_systems(Update, 
            update_orb_animations.run_if(in_state(GameScreen::Playing))
        )
        
        // ...
}
```

---

## Next Steps

After integrating this bridge layer, you can build the visual frontend:

1. **Orb Rendering** - Spawn entities for bag visualization
2. **UI Components** - Health bar, points display, multiplier indicator
3. **Animations** - Orb draw animations, damage effects, score popups
4. **Audio** - Sound effects triggered by `GameEffectEvent`
5. **Shop UI** - Item display, purchase buttons
6. **Screens** - Full UI layouts for each `GameScreen` state

The bridge layer provides all the hooks you need without coupling your visual code to the game logic.
