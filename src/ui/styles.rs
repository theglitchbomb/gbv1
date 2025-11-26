//! Common UI styles and colors used throughout the game.

use bevy::prelude::*;

/// Color palette for the game UI
pub mod colors {
    use bevy::prelude::*;

    pub const BACKGROUND: Color = Color::srgb(0.08, 0.08, 0.12);
    pub const PANEL_BG: Color = Color::srgba(0.12, 0.12, 0.18, 0.95);
    pub const PANEL_BORDER: Color = Color::srgb(0.3, 0.3, 0.4);

    pub const TEXT_PRIMARY: Color = Color::srgb(0.95, 0.95, 0.95);
    pub const TEXT_SECONDARY: Color = Color::srgb(0.7, 0.7, 0.75);
    pub const TEXT_MUTED: Color = Color::srgb(0.5, 0.5, 0.55);

    pub const ACCENT_PURPLE: Color = Color::srgb(0.6, 0.3, 0.9);
    pub const ACCENT_CYAN: Color = Color::srgb(0.2, 0.8, 0.9);
    pub const ACCENT_GOLD: Color = Color::srgb(0.95, 0.8, 0.2);

    pub const HEALTH_GREEN: Color = Color::srgb(0.3, 0.85, 0.4);
    pub const HEALTH_RED: Color = Color::srgb(0.9, 0.25, 0.25);
    pub const DANGER_RED: Color = Color::srgb(0.85, 0.2, 0.2);

    pub const BUTTON_NORMAL: Color = Color::srgb(0.25, 0.25, 0.35);
    pub const BUTTON_HOVERED: Color = Color::srgb(0.35, 0.35, 0.5);
    pub const BUTTON_PRESSED: Color = Color::srgb(0.45, 0.35, 0.6);
    pub const BUTTON_DISABLED: Color = Color::srgb(0.15, 0.15, 0.2);

    pub const MOON_ROCKS: Color = Color::srgb(0.9, 0.85, 0.6);
    pub const GLITCH_CHIPS: Color = Color::srgb(0.4, 0.9, 0.7);
    pub const POINTS: Color = Color::srgb(0.5, 0.7, 1.0);
}

/// Common font sizes
pub mod font_sizes {
    pub const TITLE: f32 = 48.0;
    pub const HEADING: f32 = 32.0;
    pub const SUBHEADING: f32 = 24.0;
    pub const BODY: f32 = 18.0;
    pub const SMALL: f32 = 14.0;
    pub const TINY: f32 = 12.0;
}

/// Common spacing values
pub mod spacing {
    use bevy::prelude::*;

    pub const TINY: Val = Val::Px(4.0);
    pub const SMALL: Val = Val::Px(8.0);
    pub const MEDIUM: Val = Val::Px(16.0);
    pub const LARGE: Val = Val::Px(24.0);
    pub const XLARGE: Val = Val::Px(32.0);
    pub const XXLARGE: Val = Val::Px(48.0);
}

/// Create a standard button style
pub fn button_style() -> Node {
    Node {
        padding: UiRect::axes(Val::Px(24.0), Val::Px(12.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(Val::Px(2.0)),
        ..default()
    }
}

/// Create a panel container style
pub fn panel_style() -> Node {
    Node {
        padding: UiRect::all(spacing::LARGE),
        border: UiRect::all(Val::Px(2.0)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        ..default()
    }
}

/// Create a full-screen container style
pub fn fullscreen_style() -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

/// Create a row layout style
pub fn row_style() -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: spacing::MEDIUM,
        ..default()
    }
}

/// Create a column layout style
pub fn column_style() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: spacing::MEDIUM,
        ..default()
    }
}
