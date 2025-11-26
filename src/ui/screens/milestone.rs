//! Milestone decision screen - choose to cash out or continue.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;

use crate::core_bridge::{CoreGame, SendGameAction};
use crate::ui::styles::{colors, font_sizes, spacing};
use crate::ui::widgets::ScreenElement;

/// Marker for cash out button
#[derive(Component)]
pub(crate) struct CashOutButton;

/// Marker for continue button
#[derive(Component)]
pub(crate) struct ContinueButton;

/// Setup the milestone decision screen
pub fn setup(mut commands: Commands, game: Res<CoreGame>) {
    info!("Setting up milestone decision screen");

    let points = game.current_points_value().unwrap_or(0);
    let level = game.current_level().map(|l| l.value()).unwrap_or(1);
    let is_final_level = level >= 7;

    // Calculate what cashing out / continuing would give
    let moon_rocks_from_cash_out = points;
    let chips_from_continue = points;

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
            // Success message
            parent.spawn((
                Text::new("MILESTONE REACHED!"),
                TextFont {
                    font_size: font_sizes::TITLE,
                    ..default()
                },
                TextColor(colors::ACCENT_GOLD),
            ));

            // Points earned
            parent.spawn((
                Text::new(format!("{} Points", points)),
                TextFont {
                    font_size: font_sizes::HEADING,
                    ..default()
                },
                TextColor(colors::POINTS),
            ));

            // Current stats
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: spacing::XLARGE,
                        margin: UiRect::vertical(spacing::MEDIUM),
                        ..default()
                    },
                ))
                .with_children(|stats| {
                    // Health
                    let health = game.current_health().map(|h| h.value()).unwrap_or(0);
                    stats.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    )).with_children(|stat| {
                        stat.spawn((
                            Text::new("Health"),
                            TextFont {
                                font_size: font_sizes::SMALL,
                                ..default()
                            },
                            TextColor(colors::TEXT_MUTED),
                        ));
                        stat.spawn((
                            Text::new(format!("{}", health)),
                            TextFont {
                                font_size: font_sizes::SUBHEADING,
                                ..default()
                            },
                            TextColor(colors::HEALTH_GREEN),
                        ));
                    });

                    // Multiplier
                    let mult = game.current_multiplier().map(|m| m.value()).unwrap_or(1.0);
                    stats.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    )).with_children(|stat| {
                        stat.spawn((
                            Text::new("Multiplier"),
                            TextFont {
                                font_size: font_sizes::SMALL,
                                ..default()
                            },
                            TextColor(colors::TEXT_MUTED),
                        ));
                        stat.spawn((
                            Text::new(format!("{:.1}x", mult)),
                            TextFont {
                                font_size: font_sizes::SUBHEADING,
                                ..default()
                            },
                            TextColor(colors::ACCENT_GOLD),
                        ));
                    });

                    // Orbs remaining
                    let orbs = game.orbs_remaining().unwrap_or(0);
                    stats.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    )).with_children(|stat| {
                        stat.spawn((
                            Text::new("Orbs Left"),
                            TextFont {
                                font_size: font_sizes::SMALL,
                                ..default()
                            },
                            TextColor(colors::TEXT_MUTED),
                        ));
                        stat.spawn((
                            Text::new(format!("{}", orbs)),
                            TextFont {
                                font_size: font_sizes::SUBHEADING,
                                ..default()
                            },
                            TextColor(colors::ACCENT_CYAN),
                        ));
                    });
                });

            // Decision buttons
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: spacing::XLARGE,
                        margin: UiRect::top(spacing::LARGE),
                        ..default()
                    },
                ))
                .with_children(|buttons| {
                    // Cash Out button
                    spawn_decision_button(
                        buttons,
                        "CASH OUT",
                        format!("+{} Moon Rocks", moon_rocks_from_cash_out),
                        colors::MOON_ROCKS,
                        CashOutButton,
                    );

                    // Continue button (only if not final level)
                    if !is_final_level {
                        spawn_decision_button(
                            buttons,
                            "CONTINUE",
                            format!("+{} Glitch Chips", chips_from_continue),
                            colors::GLITCH_CHIPS,
                            ContinueButton,
                        );
                    }
                });

            // Instructions
            parent.spawn((
                Text::new(if is_final_level {
                    "Final level! Press C to cash out"
                } else {
                    "Press C to cash out, or SPACE to continue"
                }),
                TextFont {
                    font_size: font_sizes::SMALL,
                    ..default()
                },
                TextColor(colors::TEXT_MUTED),
                Node {
                    margin: UiRect::top(spacing::LARGE),
                    ..default()
                },
            ));
        });
}

fn spawn_decision_button(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    subtitle: String,
    accent_color: Color,
    marker: impl Component,
) {
    parent
        .spawn((
            Button,
            marker,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(32.0), Val::Px(20.0)),
                border: UiRect::all(Val::Px(3.0)),
                min_width: Val::Px(200.0),
                ..default()
            },
            BackgroundColor(colors::PANEL_BG),
            BorderColor::all(accent_color),
            BorderRadius::all(Val::Px(12.0)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(title),
                TextFont {
                    font_size: font_sizes::HEADING,
                    ..default()
                },
                TextColor(colors::TEXT_PRIMARY),
            ));
            btn.spawn((
                Text::new(subtitle),
                TextFont {
                    font_size: font_sizes::BODY,
                    ..default()
                },
                TextColor(accent_color),
            ));
        });
}

/// Handle button interactions
pub fn handle_buttons(
    mut action_writer: MessageWriter<SendGameAction>,
    keyboard: Res<ButtonInput<KeyCode>>,
    game: Res<CoreGame>,
    cash_out_query: Query<&Interaction, (Changed<Interaction>, With<CashOutButton>)>,
    continue_query: Query<
        &Interaction,
        (
            Changed<Interaction>,
            With<ContinueButton>,
            Without<CashOutButton>,
        ),
    >,
) {
    let is_final_level = game.current_level().map(|l| l.value() >= 7).unwrap_or(false);

    // Handle keyboard
    if keyboard.just_pressed(KeyCode::KeyC) {
        action_writer.write(SendGameAction::cash_out());
        return;
    }

    if keyboard.just_pressed(KeyCode::Space) && !is_final_level {
        action_writer.write(SendGameAction::continue_level());
        return;
    }

    // Handle button clicks
    for interaction in &cash_out_query {
        if *interaction == Interaction::Pressed {
            action_writer.write(SendGameAction::cash_out());
            return;
        }
    }

    for interaction in &continue_query {
        if *interaction == Interaction::Pressed {
            action_writer.write(SendGameAction::continue_level());
            return;
        }
    }
}
