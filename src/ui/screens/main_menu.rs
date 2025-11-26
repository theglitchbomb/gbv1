//! Main menu screen - the entry point of the game.

use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;

use crate::core_bridge::{CoreGame, SendGameAction};
use crate::ui::styles::{colors, font_sizes, spacing};
use crate::ui::widgets::ScreenElement;

/// Marker for the start button
#[derive(Component)]
pub(crate) struct StartButton;

/// Setup the main menu screen
pub fn setup(mut commands: Commands, game: Res<CoreGame>) {
    info!("Setting up main menu screen");

    // Root container
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: spacing::XLARGE,
                ..default()
            },
            BackgroundColor(colors::BACKGROUND),
            ScreenElement,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("GLITCH BOMB"),
                TextFont {
                    font_size: font_sizes::TITLE,
                    ..default()
                },
                TextColor(colors::ACCENT_PURPLE),
            ));

            // Subtitle
            parent.spawn((
                Text::new("A roguelike deck-building adventure"),
                TextFont {
                    font_size: font_sizes::BODY,
                    ..default()
                },
                TextColor(colors::TEXT_SECONDARY),
            ));

            // Moon Rocks display
            parent.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: spacing::SMALL,
                    margin: UiRect::top(spacing::LARGE),
                    ..default()
                },
            )).with_children(|row| {
                row.spawn((
                    Text::new("Moon Rocks:"),
                    TextFont {
                        font_size: font_sizes::SUBHEADING,
                        ..default()
                    },
                    TextColor(colors::TEXT_SECONDARY),
                ));
                row.spawn((
                    Text::new(format!("{}", game.moon_rocks_value())),
                    TextFont {
                        font_size: font_sizes::SUBHEADING,
                        ..default()
                    },
                    TextColor(colors::MOON_ROCKS),
                ));
            });

            // Start button
            parent
                .spawn((
                    Button,
                    StartButton,
                    Node {
                        padding: UiRect::axes(Val::Px(48.0), Val::Px(20.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(3.0)),
                        margin: UiRect::top(spacing::XLARGE),
                        ..default()
                    },
                    BackgroundColor(colors::BUTTON_NORMAL),
                    BorderColor::all(colors::ACCENT_PURPLE),
                    BorderRadius::all(Val::Px(12.0)),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("START GAME"),
                        TextFont {
                            font_size: font_sizes::HEADING,
                            ..default()
                        },
                        TextColor(colors::TEXT_PRIMARY),
                    ));
                });

            // Instructions
            parent.spawn((
                Node {
                    margin: UiRect::top(spacing::XXLARGE),
                    ..default()
                },
            )).with_children(|container| {
                container.spawn((
                    Text::new("Press SPACE or click to start"),
                    TextFont {
                        font_size: font_sizes::SMALL,
                        ..default()
                    },
                    TextColor(colors::TEXT_MUTED),
                ));
            });
        });
}

/// Handle button interactions on the main menu
pub fn handle_buttons(
    mut action_writer: MessageWriter<SendGameAction>,
    keyboard: Res<ButtonInput<KeyCode>>,
    query: Query<&Interaction, (Changed<Interaction>, With<StartButton>)>,
) {
    // Handle keyboard
    if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::Enter) {
        action_writer.write(SendGameAction::start_game());
        return;
    }

    // Handle button click
    for interaction in &query {
        if *interaction == Interaction::Pressed {
            action_writer.write(SendGameAction::start_game());
        }
    }
}
