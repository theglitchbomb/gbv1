//! Shop screen - purchase orbs between levels.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;

use crate::core_bridge::{CoreGame, SendGameAction};
use crate::ui::styles::{colors, font_sizes, spacing};
use crate::ui::widgets::ScreenElement;
use glitch_bomb::shop::{ShopCatalog, ShopItemId, ShopTier};

/// Marker for shop item buttons
#[derive(Component)]
pub(crate) struct ShopItemButton(pub ShopItemId);

/// Marker for exit shop button
#[derive(Component)]
pub(crate) struct ExitShopButton;

/// Marker for chips display
#[derive(Component)]
pub(crate) struct ChipsDisplay;

/// Marker for moon rocks display in shop
#[derive(Component)]
pub(crate) struct ShopMoonRocksDisplay;

/// Setup the shop screen
pub fn setup(mut commands: Commands, game: Res<CoreGame>) {
    info!("Setting up shop screen");

    let chips = game.shopping_chips().map(|c| c.value()).unwrap_or(0);
    let moon_rocks = game.moon_rocks_value();
    let next_level_cost = game.next_level_cost().unwrap_or(0);
    let level_completed = game.current_level().map(|l| l.value()).unwrap_or(1);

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
            // Header
            parent
                .spawn((Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    margin: UiRect::bottom(spacing::LARGE),
                    ..default()
                },))
                .with_children(|header| {
                    // Title
                    header.spawn((
                        Text::new(format!("SHOP - Level {} Complete!", level_completed)),
                        TextFont {
                            font_size: font_sizes::HEADING,
                            ..default()
                        },
                        TextColor(colors::ACCENT_PURPLE),
                    ));

                    // Currency display
                    header
                        .spawn((Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: spacing::LARGE,
                            ..default()
                        },))
                        .with_children(|currencies| {
                            // Glitch Chips
                            currencies
                                .spawn((
                                    Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: spacing::SMALL,
                                        padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                        border: UiRect::all(Val::Px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(colors::PANEL_BG),
                                    BorderColor::all(colors::GLITCH_CHIPS),
                                    BorderRadius::all(Val::Px(6.0)),
                                ))
                                .with_children(|chip_display| {
                                    chip_display.spawn((
                                        Text::new("Chips:"),
                                        TextFont {
                                            font_size: font_sizes::BODY,
                                            ..default()
                                        },
                                        TextColor(colors::TEXT_SECONDARY),
                                    ));
                                    chip_display.spawn((
                                        Text::new(format!("{}", chips)),
                                        TextFont {
                                            font_size: font_sizes::BODY,
                                            ..default()
                                        },
                                        TextColor(colors::GLITCH_CHIPS),
                                        ChipsDisplay,
                                    ));
                                });

                            // Moon Rocks
                            currencies
                                .spawn((
                                    Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: spacing::SMALL,
                                        padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                        border: UiRect::all(Val::Px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(colors::PANEL_BG),
                                    BorderColor::all(colors::MOON_ROCKS),
                                    BorderRadius::all(Val::Px(6.0)),
                                ))
                                .with_children(|rocks_display| {
                                    rocks_display.spawn((
                                        Text::new("Moon Rocks:"),
                                        TextFont {
                                            font_size: font_sizes::BODY,
                                            ..default()
                                        },
                                        TextColor(colors::TEXT_SECONDARY),
                                    ));
                                    rocks_display.spawn((
                                        Text::new(format!("{}", moon_rocks)),
                                        TextFont {
                                            font_size: font_sizes::BODY,
                                            ..default()
                                        },
                                        TextColor(colors::MOON_ROCKS),
                                        ShopMoonRocksDisplay,
                                    ));
                                });
                        });
                });

            // Shop items - scrollable area
            parent
                .spawn((
                    Node {
                        flex_grow: 1.0,
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: spacing::MEDIUM,
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                ))
                .with_children(|shop_area| {
                    // Common tier
                    spawn_tier_section(shop_area, ShopTier::Common, &game);

                    // Rare tier
                    spawn_tier_section(shop_area, ShopTier::Rare, &game);

                    // Cosmic tier
                    spawn_tier_section(shop_area, ShopTier::Cosmic, &game);
                });

            // Footer with exit button
            parent
                .spawn((Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    margin: UiRect::top(spacing::LARGE),
                    column_gap: spacing::LARGE,
                    ..default()
                },))
                .with_children(|footer| {
                    // Next level cost info
                    footer.spawn((
                        Text::new(format!("Next level entry cost: {} Moon Rocks", next_level_cost)),
                        TextFont {
                            font_size: font_sizes::BODY,
                            ..default()
                        },
                        TextColor(colors::TEXT_SECONDARY),
                    ));

                    // Exit shop button
                    footer
                        .spawn((
                            Button,
                            ExitShopButton,
                            Node {
                                padding: UiRect::axes(Val::Px(32.0), Val::Px(16.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(colors::ACCENT_PURPLE),
                            BorderColor::all(colors::ACCENT_CYAN),
                            BorderRadius::all(Val::Px(8.0)),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new("EXIT SHOP (SPACE)"),
                                TextFont {
                                    font_size: font_sizes::BODY,
                                    ..default()
                                },
                                TextColor(colors::TEXT_PRIMARY),
                            ));
                        });
                });
        });
}

fn spawn_tier_section(parent: &mut ChildSpawnerCommands, tier: ShopTier, game: &CoreGame) {
    let tier_color = match tier {
        ShopTier::Common => colors::TEXT_SECONDARY,
        ShopTier::Rare => colors::ACCENT_CYAN,
        ShopTier::Cosmic => colors::ACCENT_GOLD,
    };

    parent
        .spawn((Node {
            flex_direction: FlexDirection::Column,
            row_gap: spacing::SMALL,
            ..default()
        },))
        .with_children(|section| {
            // Tier header
            section.spawn((
                Text::new(tier.name().to_uppercase()),
                TextFont {
                    font_size: font_sizes::SUBHEADING,
                    ..default()
                },
                TextColor(tier_color),
            ));

            // Items row
            section
                .spawn((Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: spacing::MEDIUM,
                    row_gap: spacing::MEDIUM,
                    ..default()
                },))
                .with_children(|items_row| {
                    let items = ShopCatalog::items_by_tier(tier);
                    let chips = game.shopping_chips().map(|c| c.value()).unwrap_or(0);
                    let shop_state = game.shop_state();

                    for item in items {
                        let current_price = shop_state
                            .map(|s| s.current_price(item))
                            .unwrap_or(item.base_cost);
                        let can_afford = chips >= current_price;
                        let times_purchased = shop_state
                            .map(|s| s.purchase_count(item.id))
                            .unwrap_or(0);

                        spawn_shop_item(items_row, item, current_price, can_afford, times_purchased);
                    }
                });
        });
}

fn spawn_shop_item(
    parent: &mut ChildSpawnerCommands,
    item: &'static glitch_bomb::shop::ShopItemDef,
    price: u32,
    can_afford: bool,
    times_purchased: u32,
) {
    let bg_color = if can_afford {
        colors::PANEL_BG
    } else {
        colors::BUTTON_DISABLED
    };

    let border_color = match item.tier {
        ShopTier::Common => colors::PANEL_BORDER,
        ShopTier::Rare => colors::ACCENT_CYAN,
        ShopTier::Cosmic => colors::ACCENT_GOLD,
    };

    parent
        .spawn((
            Button,
            ShopItemButton(item.id),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(2.0)),
                min_width: Val::Px(140.0),
                ..default()
            },
            BackgroundColor(bg_color),
            BorderColor::all(border_color),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .with_children(|card| {
            // Item name
            card.spawn((
                Text::new(item.name),
                TextFont {
                    font_size: font_sizes::BODY,
                    ..default()
                },
                TextColor(if can_afford {
                    colors::TEXT_PRIMARY
                } else {
                    colors::TEXT_MUTED
                }),
            ));

            // Description
            card.spawn((
                Text::new(item.description),
                TextFont {
                    font_size: font_sizes::SMALL,
                    ..default()
                },
                TextColor(colors::TEXT_SECONDARY),
            ));

            // Price
            card.spawn((
                Text::new(format!("{} chips", price)),
                TextFont {
                    font_size: font_sizes::SMALL,
                    ..default()
                },
                TextColor(if can_afford {
                    colors::GLITCH_CHIPS
                } else {
                    colors::DANGER_RED
                }),
            ));

            // Times purchased
            if times_purchased > 0 {
                card.spawn((
                    Text::new(format!("Owned: {}", times_purchased)),
                    TextFont {
                        font_size: font_sizes::TINY,
                        ..default()
                    },
                    TextColor(colors::TEXT_MUTED),
                ));
            }
        });
}

/// Update the shop display
pub fn update_display(
    game: Res<CoreGame>,
    mut chips_query: Query<&mut Text, With<ChipsDisplay>>,
    mut rocks_query: Query<&mut Text, (With<ShopMoonRocksDisplay>, Without<ChipsDisplay>)>,
) {
    let chips = game.shopping_chips().map(|c| c.value()).unwrap_or(0);
    let moon_rocks = game.moon_rocks_value();

    if let Ok(mut text) = chips_query.single_mut() {
        **text = format!("{}", chips);
    }

    if let Ok(mut text) = rocks_query.single_mut() {
        **text = format!("{}", moon_rocks);
    }
}

/// Handle shop button interactions
pub fn handle_buttons(
    mut action_writer: MessageWriter<SendGameAction>,
    keyboard: Res<ButtonInput<KeyCode>>,
    game: Res<CoreGame>,
    item_query: Query<(&Interaction, &ShopItemButton), Changed<Interaction>>,
    exit_query: Query<&Interaction, (Changed<Interaction>, With<ExitShopButton>)>,
) {
    // Handle keyboard - Space to exit
    if keyboard.just_pressed(KeyCode::Space) {
        action_writer.write(SendGameAction::exit_shop());
        return;
    }

    // Handle exit button click
    for interaction in &exit_query {
        if *interaction == Interaction::Pressed {
            action_writer.write(SendGameAction::exit_shop());
            return;
        }
    }

    // Handle item purchases
    for (interaction, shop_item) in &item_query {
        if *interaction == Interaction::Pressed {
            // Check if we can afford it
            let chips = game.shopping_chips().map(|c| c.value()).unwrap_or(0);
            if let Some(shop_state) = game.shop_state() {
                if let Some(item) = ShopCatalog::get_item(shop_item.0) {
                    let price = shop_state.current_price(item);
                    if chips >= price {
                        action_writer.write(SendGameAction::purchase_item(shop_item.0));
                    }
                }
            }
        }
    }
}
