//! Reusable UI widgets and components.

use bevy::ecs::hierarchy::{ChildOf, RelatedSpawnerCommands};
use bevy::prelude::*;

use super::styles::{colors, font_sizes};

/// Marker component for UI elements that should be cleaned up on screen exit
#[derive(Component)]
pub struct ScreenElement;

/// Marker component for interactive buttons
#[derive(Component)]
pub struct GameButton;

/// System to handle button interactions (color changes)
pub fn button_interaction_system(
    mut query: Query<
        (&Interaction, &mut BackgroundColor, &mut BorderColor),
        (Changed<Interaction>, With<GameButton>),
    >,
) {
    for (interaction, mut bg_color, mut border_color) in &mut query {
        match *interaction {
            Interaction::Pressed => {
                *bg_color = colors::BUTTON_PRESSED.into();
                *border_color = colors::ACCENT_PURPLE.into();
            }
            Interaction::Hovered => {
                *bg_color = colors::BUTTON_HOVERED.into();
                *border_color = colors::ACCENT_CYAN.into();
            }
            Interaction::None => {
                *bg_color = colors::BUTTON_NORMAL.into();
                *border_color = colors::PANEL_BORDER.into();
            }
        }
    }
}

/// Spawn a styled button with text
pub fn spawn_button<'a>(
    commands: &'a mut Commands,
    text: impl Into<String>,
    marker: impl Component,
) -> Entity {
    commands
        .spawn((
            Button,
            GameButton,
            marker,
            ScreenElement,
            Node {
                padding: UiRect::axes(Val::Px(32.0), Val::Px(16.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                min_width: Val::Px(200.0),
                ..default()
            },
            BackgroundColor(colors::BUTTON_NORMAL),
            BorderColor::all(colors::PANEL_BORDER),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(text),
                TextFont {
                    font_size: font_sizes::BODY,
                    ..default()
                },
                TextColor(colors::TEXT_PRIMARY),
            ));
        })
        .id()
}

/// Spawn a styled text label
pub fn spawn_label<'a>(
    commands: &'a mut Commands,
    text: impl Into<String>,
    font_size: f32,
    color: Color,
) -> Entity {
    commands
        .spawn((
            Text::new(text),
            TextFont {
                font_size,
                ..default()
            },
            TextColor(color),
            ScreenElement,
        ))
        .id()
}

/// Spawn a panel container
pub fn spawn_panel<'a>(commands: &'a mut Commands, children: impl FnOnce(&mut RelatedSpawnerCommands<ChildOf>)) -> Entity {
    commands
        .spawn((
            Node {
                padding: UiRect::all(Val::Px(24.0)),
                border: UiRect::all(Val::Px(2.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(16.0),
                ..default()
            },
            BackgroundColor(colors::PANEL_BG),
            BorderColor::all(colors::PANEL_BORDER),
            BorderRadius::all(Val::Px(12.0)),
            ScreenElement,
        ))
        .with_children(children)
        .id()
}

/// Despawn all entities with ScreenElement component
pub fn despawn_screen(mut commands: Commands, query: Query<Entity, With<ScreenElement>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
