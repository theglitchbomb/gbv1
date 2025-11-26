//! Playing screen - the main gameplay screen where players draw orbs.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;

use crate::core_bridge::{CoreGame, SendGameAction};
use crate::ui::styles::{colors, font_sizes, spacing};
use crate::ui::widgets::ScreenElement;

/// Marker for the draw button
#[derive(Component)]
pub(crate) struct DrawButton;

/// Marker for the points display
#[derive(Component)]
pub(crate) struct PointsDisplay;

/// Marker for the health display
#[derive(Component)]
pub(crate) struct HealthDisplay;

/// Marker for the multiplier display
#[derive(Component)]
pub(crate) struct MultiplierDisplay;

/// Marker for the orbs remaining display
#[derive(Component)]
pub(crate) struct OrbsDisplay;

/// Marker for the milestone display
#[derive(Component)]
pub(crate) struct MilestoneDisplay;

/// Marker for the moon rocks display
#[derive(Component)]
pub(crate) struct MoonRocksDisplay;

/// Marker for the round/level info display
#[derive(Component)]
pub(crate) struct RoundLevelDisplay;

/// Setup the playing screen
pub fn setup(mut commands: Commands, game: Res<CoreGame>) {
    info!("Setting up playing screen");

    // If we're awaiting round start, we need to start the round first
    if let Some(round_phase) = game.round_phase() {
        if matches!(
            round_phase,
            glitch_bomb::round::RoundPhase::AwaitingStart(_)
        ) {
            // The game will auto-start the round
        }
    }

    // Root container
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(spacing::LARGE),
                ..default()
            },
            BackgroundColor(colors::BACKGROUND),
            ScreenElement,
        ))
        .with_children(|parent| {
            // Top bar - Moon Rocks and Round/Level info
            spawn_top_bar(parent, &game);

            // Main game area
            parent
                .spawn((Node {
                    flex_grow: 1.0,
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: spacing::LARGE,
                    ..default()
                },))
                .with_children(|main| {
                    // Stats panel
                    spawn_stats_panel(main, &game);

                    // Draw button
                    spawn_draw_button(main);

                    // Instructions
                    main.spawn((
                        Text::new("Press SPACE to draw an orb"),
                        TextFont {
                            font_size: font_sizes::SMALL,
                            ..default()
                        },
                        TextColor(colors::TEXT_MUTED),
                    ));
                });
        });
}

fn spawn_top_bar(parent: &mut ChildSpawnerCommands, game: &CoreGame) {
    parent
        .spawn((Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::all(spacing::MEDIUM),
            ..default()
        },))
        .with_children(|bar| {
            // Round/Level info
            bar.spawn((Node {
                flex_direction: FlexDirection::Row,
                column_gap: spacing::MEDIUM,
                ..default()
            },))
                .with_children(|left| {
                    let round = game.current_round().map(|r| r.value()).unwrap_or(1);
                    let level = game.current_level().map(|l| l.value()).unwrap_or(1);

                    left.spawn((
                        Text::new(format!("Round {} - Level {}", round, level)),
                        TextFont {
                            font_size: font_sizes::SUBHEADING,
                            ..default()
                        },
                        TextColor(colors::TEXT_PRIMARY),
                        RoundLevelDisplay,
                    ));
                });

            // Moon Rocks
            bar.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: spacing::SMALL,
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(colors::PANEL_BG),
                BorderColor::all(colors::MOON_ROCKS),
                BorderRadius::all(Val::Px(8.0)),
            ))
            .with_children(|rocks| {
                rocks.spawn((
                    Text::new("Moon Rocks:"),
                    TextFont {
                        font_size: font_sizes::BODY,
                        ..default()
                    },
                    TextColor(colors::TEXT_SECONDARY),
                ));
                rocks.spawn((
                    Text::new(format!("{}", game.moon_rocks_value())),
                    TextFont {
                        font_size: font_sizes::BODY,
                        ..default()
                    },
                    TextColor(colors::MOON_ROCKS),
                    MoonRocksDisplay,
                ));
            });
        });
}

fn spawn_stats_panel(parent: &mut ChildSpawnerCommands, game: &CoreGame) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(spacing::LARGE),
                border: UiRect::all(Val::Px(2.0)),
                row_gap: spacing::MEDIUM,
                min_width: Val::Px(400.0),
                ..default()
            },
            BackgroundColor(colors::PANEL_BG),
            BorderColor::all(colors::PANEL_BORDER),
            BorderRadius::all(Val::Px(16.0)),
        ))
        .with_children(|panel| {
            // Milestone progress
            let points = game.current_points_value().unwrap_or(0);
            let milestone = game.current_milestone().unwrap_or(20);

            panel
                .spawn((Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: spacing::SMALL,
                    ..default()
                },))
                .with_children(|milestone_container| {
                    milestone_container.spawn((
                        Text::new("MILESTONE"),
                        TextFont {
                            font_size: font_sizes::SMALL,
                            ..default()
                        },
                        TextColor(colors::TEXT_MUTED),
                    ));

                    milestone_container.spawn((
                        Text::new(format!("{} / {}", points, milestone)),
                        TextFont {
                            font_size: font_sizes::TITLE,
                            ..default()
                        },
                        TextColor(colors::POINTS),
                        MilestoneDisplay,
                    ));

                    // Progress bar
                    spawn_progress_bar(milestone_container, points, milestone);
                });

            // Stats row
            panel
                .spawn((Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceEvenly,
                    width: Val::Percent(100.0),
                    margin: UiRect::top(spacing::MEDIUM),
                    ..default()
                },))
                .with_children(|stats| {
                    // Health
                    spawn_stat_box(
                        stats,
                        "HEALTH",
                        format!("{}", game.current_health().map(|h| h.value()).unwrap_or(5)),
                        colors::HEALTH_GREEN,
                        HealthDisplay,
                    );

                    // Multiplier
                    spawn_stat_box(
                        stats,
                        "MULT",
                        format!(
                            "{:.1}x",
                            game.current_multiplier().map(|m| m.value()).unwrap_or(1.0)
                        ),
                        colors::ACCENT_GOLD,
                        MultiplierDisplay,
                    );

                    // Orbs remaining
                    spawn_stat_box(
                        stats,
                        "ORBS",
                        format!("{}", game.orbs_remaining().unwrap_or(0)),
                        colors::ACCENT_CYAN,
                        OrbsDisplay,
                    );
                });
        });
}

fn spawn_progress_bar(parent: &mut ChildSpawnerCommands, current: u32, max: u32) {
    let progress = (current as f32 / max as f32).min(1.0);

    parent
        .spawn((
            Node {
                width: Val::Px(300.0),
                height: Val::Px(20.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.15, 1.0)),
            BorderColor::all(colors::PANEL_BORDER),
            BorderRadius::all(Val::Px(4.0)),
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: Val::Percent(progress * 100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(colors::POINTS),
                BorderRadius::all(Val::Px(2.0)),
                PointsDisplay,
            ));
        });
}

fn spawn_stat_box(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    value: String,
    color: Color,
    marker: impl Component,
) {
    parent
        .spawn((Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(spacing::MEDIUM),
            ..default()
        },))
        .with_children(|stat| {
            stat.spawn((
                Text::new(label),
                TextFont {
                    font_size: font_sizes::TINY,
                    ..default()
                },
                TextColor(colors::TEXT_MUTED),
            ));
            stat.spawn((
                Text::new(value),
                TextFont {
                    font_size: font_sizes::HEADING,
                    ..default()
                },
                TextColor(color),
                marker,
            ));
        });
}

fn spawn_draw_button(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Button,
            DrawButton,
            Node {
                padding: UiRect::axes(Val::Px(64.0), Val::Px(24.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(3.0)),
                margin: UiRect::top(spacing::LARGE),
                ..default()
            },
            BackgroundColor(colors::ACCENT_PURPLE),
            BorderColor::all(colors::ACCENT_CYAN),
            BorderRadius::all(Val::Px(16.0)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new("DRAW ORB"),
                TextFont {
                    font_size: font_sizes::HEADING,
                    ..default()
                },
                TextColor(colors::TEXT_PRIMARY),
            ));
        });
}

/// Update the display based on game state
pub fn update_display(
    game: Res<CoreGame>,
    mut milestone_query: Query<&mut Text, With<MilestoneDisplay>>,
    mut health_query: Query<&mut Text, (With<HealthDisplay>, Without<MilestoneDisplay>)>,
    mut mult_query: Query<
        &mut Text,
        (
            With<MultiplierDisplay>,
            Without<MilestoneDisplay>,
            Without<HealthDisplay>,
        ),
    >,
    mut orbs_query: Query<
        &mut Text,
        (
            With<OrbsDisplay>,
            Without<MilestoneDisplay>,
            Without<HealthDisplay>,
            Without<MultiplierDisplay>,
        ),
    >,
    mut moon_rocks_query: Query<
        &mut Text,
        (
            With<MoonRocksDisplay>,
            Without<MilestoneDisplay>,
            Without<HealthDisplay>,
            Without<MultiplierDisplay>,
            Without<OrbsDisplay>,
        ),
    >,
    mut health_color_query: Query<&mut TextColor, With<HealthDisplay>>,
) {
    let points = game.current_points_value().unwrap_or(0);
    let milestone = game.current_milestone().unwrap_or(20);
    let health = game.current_health().map(|h| h.value()).unwrap_or(5);
    let mult = game.current_multiplier().map(|m| m.value()).unwrap_or(1.0);
    let orbs = game.orbs_remaining().unwrap_or(0);
    let moon_rocks = game.moon_rocks_value();

    // Update milestone
    if let Ok(mut text) = milestone_query.single_mut() {
        **text = format!("{} / {}", points, milestone);
    }

    // Update health
    if let Ok(mut text) = health_query.single_mut() {
        **text = format!("{}", health);
    }

    // Update health color based on value
    if let Ok(mut color) = health_color_query.single_mut() {
        *color = if health <= 2 {
            TextColor(colors::HEALTH_RED)
        } else {
            TextColor(colors::HEALTH_GREEN)
        };
    }

    // Update multiplier
    if let Ok(mut text) = mult_query.single_mut() {
        **text = format!("{:.1}x", mult);
    }

    // Update orbs
    if let Ok(mut text) = orbs_query.single_mut() {
        **text = format!("{}", orbs);
    }

    // Update moon rocks
    if let Ok(mut text) = moon_rocks_query.single_mut() {
        **text = format!("{}", moon_rocks);
    }
}

/// Handle input during gameplay
pub fn handle_input(
    mut action_writer: MessageWriter<SendGameAction>,
    keyboard: Res<ButtonInput<KeyCode>>,
    game: Res<CoreGame>,
    query: Query<&Interaction, (Changed<Interaction>, With<DrawButton>)>,
) {
    // Check if we need to start the round first
    if let Some(round_phase) = game.round_phase() {
        if matches!(
            round_phase,
            glitch_bomb::round::RoundPhase::AwaitingStart(_)
        ) {
            // Auto-start the round
            action_writer.write(SendGameAction::start_round());
            return;
        }
    }

    // Handle keyboard - Space to draw
    if keyboard.just_pressed(KeyCode::Space) {
        if game.is_drawing() {
            action_writer.write(SendGameAction::draw_orb());
        }
        return;
    }

    // Handle button click
    for interaction in &query {
        if *interaction == Interaction::Pressed {
            if game.is_drawing() {
                action_writer.write(SendGameAction::draw_orb());
            }
        }
    }
}

// ============================================================================
// Level Lost screen (brief transition)
// ============================================================================

/// Marker for continue button on level lost screen
#[derive(Component)]
pub(crate) struct LevelLostContinueButton;

/// Setup the level lost screen
pub fn setup_level_lost(mut commands: Commands, game: Res<CoreGame>) {
    info!("Setting up level lost screen");

    let (title, message) = if let Some(phase) = game.level_phase() {
        match phase {
            glitch_bomb::level::LevelPhase::Dead(_) => ("YOU DIED!", "A bomb was your undoing..."),
            glitch_bomb::level::LevelPhase::BagDepleted(_) => (
                "BAG DEPLETED!",
                "Not enough points to reach the milestone...",
            ),
            _ => ("ROUND LOST", "Better luck next time..."),
        }
    } else {
        ("ROUND LOST", "Better luck next time...")
    };

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: spacing::LARGE,
                ..default()
            },
            BackgroundColor(colors::BACKGROUND),
            ScreenElement,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(title),
                TextFont {
                    font_size: font_sizes::TITLE,
                    ..default()
                },
                TextColor(colors::DANGER_RED),
            ));

            parent.spawn((
                Text::new(message),
                TextFont {
                    font_size: font_sizes::BODY,
                    ..default()
                },
                TextColor(colors::TEXT_SECONDARY),
            ));

            parent.spawn((
                Text::new(format!("Moon Rocks: {}", game.moon_rocks_value())),
                TextFont {
                    font_size: font_sizes::SUBHEADING,
                    ..default()
                },
                TextColor(colors::MOON_ROCKS),
            ));

            // Continue button
            parent
                .spawn((
                    Button,
                    LevelLostContinueButton,
                    Node {
                        padding: UiRect::axes(Val::Px(32.0), Val::Px(16.0)),
                        margin: UiRect::top(spacing::LARGE),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(colors::BUTTON_NORMAL),
                    BorderColor::all(colors::PANEL_BORDER),
                    BorderRadius::all(Val::Px(8.0)),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("CONTINUE"),
                        TextFont {
                            font_size: font_sizes::BODY,
                            ..default()
                        },
                        TextColor(colors::TEXT_PRIMARY),
                    ));
                });

            parent.spawn((
                Text::new("Press SPACE to continue"),
                TextFont {
                    font_size: font_sizes::SMALL,
                    ..default()
                },
                TextColor(colors::TEXT_MUTED),
            ));
        });
}

/// Handle input on level lost screen
pub fn handle_level_lost(
    keyboard: Res<ButtonInput<KeyCode>>,
    query: Query<&Interaction, (Changed<Interaction>, With<LevelLostContinueButton>)>,
    game: Res<CoreGame>,
    mut _action_writer: MessageWriter<SendGameAction>,
) {
    let should_continue =
        keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::Enter);

    let button_pressed = query
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed);

    if should_continue || button_pressed {
        // Check if we should go to between rounds or game over
        if game.is_between_rounds() {
            // State sync will handle the transition
        } else if game.is_ended() {
            // State sync will handle the transition
        }
        // The state sync system will automatically transition us
    }
}
