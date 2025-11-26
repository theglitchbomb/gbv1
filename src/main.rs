// Support configuring Bevy lints within code.
#![cfg_attr(bevy_lint, feature(register_tool), register_tool(bevy))]
// Disable console on Windows for non-dev builds.
#![cfg_attr(not(feature = "dev"), windows_subsystem = "windows")]

//! Glitch Bomb - A roguelike deck-building game
//!
//! This is the main entry point for the Bevy-based frontend.

use bevy::{asset::AssetMetaCheck, prelude::*};

mod core_bridge;
mod ui;

use core_bridge::CoreBridgePlugin;
use ui::UiPlugin;

fn main() -> AppExit {
    App::new().add_plugins(AppPlugin).run()
}

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        // Add Bevy plugins
        app.add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    // Wasm builds will check for meta files (that don't exist) if this isn't set.
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Window {
                        title: "Glitch Bomb".to_string(),
                        resolution: (1280, 720).into(),
                        fit_canvas_to_parent: true,
                        ..default()
                    }
                    .into(),
                    ..default()
                }),
        );

        // Set background color
        app.insert_resource(ClearColor(Color::srgb(0.08, 0.08, 0.12)));

        // Add core game bridge plugin
        app.add_plugins(CoreBridgePlugin);

        // Add UI plugin
        app.add_plugins(UiPlugin);

        // Setup camera
        app.add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands) {
    // Spawn the main camera
    commands.spawn((Name::new("Camera"), Camera2d));

    info!("Glitch Bomb initialized - Welcome!");
}
