//! Between rounds screen - shows round summary and allows starting next round.

use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;

use crate::core_bridge::{CoreGame, GamePhase, SendGameAction};
use crate::ui::styles::{colors, font_sizes, spacing};
use crate::ui::widgets::ScreenElement;

/// Marker for start next round button
#[derive(Component)]
pub(crate) struct StartNextRoundButton;

/// Setup the between rounds screen
pub fn setup(mut commands: Commands, game: Res<CoreGame>) {
    info!("Setting up between rounds screen");

    let moon_rocks = game.moon_rocks_value();

    // Get round info from phase
    let (completed_round, next_round, outcome_text) = match game.phase() {
        GamePhase::BetweenRounds(state) => {
            let outcome = match &state.round_outcome {
                glitch_bomb::round::RoundOutcome::CashedOut { level, moon_rocks_earned, net } => {
                    format!(
                        "Cashed out at Level {} for {} Moon Rocks (net: {:+})",
                        level.value(),
                        moon_rocks_earned.value(),
                        net
                    )
                }
                glitch_bomb::round::RoundOutcome::ForcedCashOut { level, moon_rocks_earned, net } => {
                    format!(
                        "Forced cash out at Level {} for {} Moon Rocks (net: {:+})",
                        level.value(),
                        moon_rocks_earned.value(),
                        net
                    )
                }
                glitch_bomb::round::RoundOutcome::Lost { level, reason, net } => {
                    let reason_str = match reason {
                        glitch_bomb::round::RoundLossReason::Death { .. } => "died",
                        glitch_bomb::round::RoundLossReason::BagDepleted { .. } => "bag depleted",
                    };
                    format!(
                        "Lost at Level {} ({}) (net: {:+})",
                        level.value(),
                        reason_str,
                        net
                    )
                }
            };
            (state.completed_round.value(), state.next_round.value(), outcome)
        }
        _ => (0, 0, "Unknown outcome".to_string()),
    };

    // Check if player can afford next round
    let entry_cost = glitch_bomb::config::level_entry_cost(1);
    let can_afford = moon_rocks >= entry_cost;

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
                Text::new(format!("ROUND {} COMPLETE", completed_round)),
                TextFont {
                    font_size: font_sizes::TITLE,
                    ..default()
                },
                TextColor(colors::ACCENT_PURPLE),
            ));

            // Outcome
            parent.spawn((
                Text::new(outcome_text),
                TextFont {
                    font_size: font_sizes::BODY,
                    ..default()
                },
                TextColor(colors::TEXT_SECONDARY),
            ));

            // Stats panel
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(spacing::LARGE),
                        border: UiRect::all(Val::Px(2.0)),
                        row_gap: spacing::MEDIUM,
                        margin: UiRect::vertical(spacing::MEDIUM),
                        ..default()
                    },
                    BackgroundColor(colors::PANEL_BG),
                    BorderColor::all(colors::PANEL_BORDER),
                    BorderRadius::all(Val::Px(12.0)),
                ))
                .with_children(|panel| {
                    // Current Moon Rocks
                    panel
                        .spawn((Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: spacing::SMALL,
                            ..default()
                        },))
                        .with_children(|row| {
                            row.spawn((
                                Text::new("Current Moon Rocks:"),
                                TextFont {
                                    font_size: font_sizes::SUBHEADING,
                                    ..default()
                                },
                                TextColor(colors::TEXT_SECONDARY),
                            ));
                            row.spawn((
                                Text::new(format!("{}", moon_rocks)),
                                TextFont {
                                    font_size: font_sizes::HEADING,
                                    ..default()
                                },
                                TextColor(colors::MOON_ROCKS),
                            ));
                        });

                    // Next round info
                    panel.spawn((
                        Text::new(format!("Next: Round {} (Entry: {} Moon Rocks)", next_round, entry_cost)),
                        TextFont {
                            font_size: font_sizes::BODY,
                            ..default()
                        },
                        TextColor(colors::TEXT_SECONDARY),
                    ));
                });

            // Start next round button
            if can_afford {
                parent
                    .spawn((
                        Button,
                        StartNextRoundButton,
                        Node {
                            padding: UiRect::axes(Val::Px(48.0), Val::Px(20.0)),
                            border: UiRect::all(Val::Px(3.0)),
                            margin: UiRect::top(spacing::MEDIUM),
                            ..default()
                        },
                        BackgroundColor(colors::ACCENT_PURPLE),
                        BorderColor::all(colors::ACCENT_CYAN),
                        BorderRadius::all(Val::Px(12.0)),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new(format!("START ROUND {}", next_round)),
                            TextFont {
                                font_size: font_sizes::HEADING,
                                ..default()
                            },
                            TextColor(colors::TEXT_PRIMARY),
                        ));
                    });

                parent.spawn((
                    Text::new("Press SPACE to start next round"),
                    TextFont {
                        font_size: font_sizes::SMALL,
                        ..default()
                    },
                    TextColor(colors::TEXT_MUTED),
                ));
            } else {
                parent.spawn((
                    Text::new("Not enough Moon Rocks to start next round!"),
                    TextFont {
                        font_size: font_sizes::BODY,
                        ..default()
                    },
                    TextColor(colors::DANGER_RED),
                ));
            }
        });
}

/// Handle button interactions
pub fn handle_buttons(
    mut action_writer: MessageWriter<SendGameAction>,
    keyboard: Res<ButtonInput<KeyCode>>,
    game: Res<CoreGame>,
    query: Query<&Interaction, (Changed<Interaction>, With<StartNextRoundButton>)>,
) {
    // Check if can afford
    let entry_cost = glitch_bomb::config::level_entry_cost(1);
    let can_afford = game.moon_rocks_value() >= entry_cost;

    if !can_afford {
        return;
    }

    // Handle keyboard
    if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::Enter) {
        action_writer.write(SendGameAction::start_next_round());
        return;
    }

    // Handle button click
    for interaction in &query {
        if *interaction == Interaction::Pressed {
            action_writer.write(SendGameAction::start_next_round());
        }
    }
}
