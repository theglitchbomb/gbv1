//! Game over screen - shows final results and allows restarting.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;

use crate::core_bridge::{CoreGame, GamePhase, ResetGame};
use crate::ui::styles::{colors, font_sizes, spacing};
use crate::ui::widgets::ScreenElement;

/// Marker for play again button
#[derive(Component)]
pub(crate) struct PlayAgainButton;

/// Setup the game over screen
pub fn setup(mut commands: Commands, game: Res<CoreGame>) {
    info!("Setting up game over screen");

    let (title, title_color, is_success) = match game.phase() {
        GamePhase::GameOver(state) => (
            "CONGRATULATIONS!",
            colors::ACCENT_GOLD,
            true,
        ),
        GamePhase::Bankrupt(_) => (
            "BANKRUPT!",
            colors::DANGER_RED,
            false,
        ),
        _ => ("GAME OVER", colors::TEXT_PRIMARY, false),
    };

    let final_score = game.moon_rocks_value();
    let stats = &game.state().stats;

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
            // Title
            parent.spawn((
                Text::new(title),
                TextFont {
                    font_size: font_sizes::TITLE,
                    ..default()
                },
                TextColor(title_color),
            ));

            // Subtitle based on outcome
            if is_success {
                parent.spawn((
                    Text::new("You completed all 5 rounds!"),
                    TextFont {
                        font_size: font_sizes::BODY,
                        ..default()
                    },
                    TextColor(colors::TEXT_SECONDARY),
                ));
            } else {
                parent.spawn((
                    Text::new("Your adventure has come to an end..."),
                    TextFont {
                        font_size: font_sizes::BODY,
                        ..default()
                    },
                    TextColor(colors::TEXT_SECONDARY),
                ));
            }

            // Final score
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(spacing::LARGE),
                        border: UiRect::all(Val::Px(3.0)),
                        margin: UiRect::vertical(spacing::MEDIUM),
                        ..default()
                    },
                    BackgroundColor(colors::PANEL_BG),
                    BorderColor::all(colors::MOON_ROCKS),
                    BorderRadius::all(Val::Px(16.0)),
                ))
                .with_children(|score_panel| {
                    score_panel.spawn((
                        Text::new("FINAL SCORE"),
                        TextFont {
                            font_size: font_sizes::SUBHEADING,
                            ..default()
                        },
                        TextColor(colors::TEXT_MUTED),
                    ));
                    score_panel.spawn((
                        Text::new(format!("{}", final_score)),
                        TextFont {
                            font_size: 64.0,
                            ..default()
                        },
                        TextColor(colors::MOON_ROCKS),
                    ));
                    score_panel.spawn((
                        Text::new("Moon Rocks"),
                        TextFont {
                            font_size: font_sizes::BODY,
                            ..default()
                        },
                        TextColor(colors::TEXT_SECONDARY),
                    ));
                });

            // Stats
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: spacing::XLARGE,
                        margin: UiRect::bottom(spacing::LARGE),
                        ..default()
                    },
                ))
                .with_children(|stats_row| {
                    spawn_stat(stats_row, "Rounds", format!("{}/5", stats.rounds_completed));
                    spawn_stat(stats_row, "Levels", format!("{}", stats.total_levels_completed));
                    spawn_stat(stats_row, "Points", format!("{}", stats.total_points_earned));
                    spawn_stat(stats_row, "Orbs Drawn", format!("{}", stats.total_orbs_drawn));
                });

            // Tiebreaker stats
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: spacing::LARGE,
                        margin: UiRect::bottom(spacing::LARGE),
                        ..default()
                    },
                ))
                .with_children(|tiebreaker_row| {
                    tiebreaker_row
                        .spawn((Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            ..default()
                        },))
                        .with_children(|col| {
                            col.spawn((
                                Text::new("Best Round Net"),
                                TextFont {
                                    font_size: font_sizes::TINY,
                                    ..default()
                                },
                                TextColor(colors::TEXT_MUTED),
                            ));
                            col.spawn((
                                Text::new(format!("{:+}", stats.best_round_net)),
                                TextFont {
                                    font_size: font_sizes::BODY,
                                    ..default()
                                },
                                TextColor(if stats.best_round_net >= 0 {
                                    colors::HEALTH_GREEN
                                } else {
                                    colors::DANGER_RED
                                }),
                            ));
                        });

                    tiebreaker_row
                        .spawn((Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            ..default()
                        },))
                        .with_children(|col| {
                            col.spawn((
                                Text::new("Best Level Points"),
                                TextFont {
                                    font_size: font_sizes::TINY,
                                    ..default()
                                },
                                TextColor(colors::TEXT_MUTED),
                            ));
                            col.spawn((
                                Text::new(format!("{}", stats.best_level_points)),
                                TextFont {
                                    font_size: font_sizes::BODY,
                                    ..default()
                                },
                                TextColor(colors::POINTS),
                            ));
                        });
                });

            // Play again button
            parent
                .spawn((
                    Button,
                    PlayAgainButton,
                    Node {
                        padding: UiRect::axes(Val::Px(48.0), Val::Px(20.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(colors::ACCENT_PURPLE),
                    BorderColor::all(colors::ACCENT_CYAN),
                    BorderRadius::all(Val::Px(12.0)),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("PLAY AGAIN"),
                        TextFont {
                            font_size: font_sizes::HEADING,
                            ..default()
                        },
                        TextColor(colors::TEXT_PRIMARY),
                    ));
                });

            parent.spawn((
                Text::new("Press SPACE to play again"),
                TextFont {
                    font_size: font_sizes::SMALL,
                    ..default()
                },
                TextColor(colors::TEXT_MUTED),
            ));
        });
}

fn spawn_stat(parent: &mut ChildSpawnerCommands, label: &str, value: String) {
    parent
        .spawn((Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },))
        .with_children(|col| {
            col.spawn((
                Text::new(label),
                TextFont {
                    font_size: font_sizes::SMALL,
                    ..default()
                },
                TextColor(colors::TEXT_MUTED),
            ));
            col.spawn((
                Text::new(value),
                TextFont {
                    font_size: font_sizes::SUBHEADING,
                    ..default()
                },
                TextColor(colors::TEXT_PRIMARY),
            ));
        });
}

/// Handle button interactions
pub fn handle_buttons(
    mut reset_writer: MessageWriter<ResetGame>,
    keyboard: Res<ButtonInput<KeyCode>>,
    query: Query<&Interaction, (Changed<Interaction>, With<PlayAgainButton>)>,
) {
    // Handle keyboard
    if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::Enter) {
        reset_writer.write(ResetGame);
        return;
    }

    // Handle button click
    for interaction in &query {
        if *interaction == Interaction::Pressed {
            reset_writer.write(ResetGame);
        }
    }
}
