//! Glitch Bomb - Dioxus Frontend
//!
//! A fully interactive web frontend for the Glitch Bomb game.

#![allow(non_snake_case)]

use dioxus::prelude::*;
use glitch_bomb::game::{GamePhase, GameState, GameAction, get_full_summary};
use glitch_bomb::level::{LevelPhase, LevelAction, DrawRecord};
use glitch_bomb::round::{RoundPhase, RoundAction};
use glitch_bomb::shop::ShopItemId;
use glitch_bomb::ui::components::*;
use glitch_bomb::ui::styles::GAME_STYLES;

fn main() {
    dioxus::launch(App);
}

// =============================================================================
// MAIN APP COMPONENT
// =============================================================================

fn App() -> Element {
    // Main game state signal
    let mut game_state = use_signal(GameState::new);
    // Track the last drawn orb for animation/display
    let mut _last_draw: Signal<Option<DrawRecord>> = use_signal(|| None);
    // Message log for feedback (game log entries)
    let mut log_entries: Signal<Vec<LogEntry>> = use_signal(Vec::new);
    // Active tab state
    let mut active_tab = use_signal(|| ActiveTab::Profit);
    // Content panel state
    let mut content_panel = use_signal(|| ContentPanel::Profit);
    // Point history for the chart
    let mut point_history: Signal<Vec<PointHistoryEntry>> = use_signal(Vec::new);
    // Animation/UI state
    let mut is_shaking = use_signal(|| false);
    let mut show_red_flash = use_signal(|| false);
    let mut animation_color = use_signal(|| AnimationColor::Neutral);
    // Confirmation dialog state
    let mut showing_confirmation = use_signal(|| false);
    // Cumulative cost tracker
    let mut cumulative_cost = use_signal(|| 0u32);

    // Helper to add a log entry
    let mut add_log = move |entry_type: LogEntryType, content: String, css: &str| {
        log_entries.write().push(LogEntry {
            timestamp: get_timestamp(),
            entry_type,
            formatted_content: content,
            css_class: css.to_string(),
        });
        // Keep only last 50 entries
        if log_entries.read().len() > 50 {
            log_entries.write().remove(0);
        }
    };

    // Dispatch game action
    let dispatch_action = move |action: GameAction| {
        let current_state = game_state.read().clone();
        match glitch_bomb::game::apply_action(current_state, action.clone()) {
            Ok(result) => {
                // Extract effects and update UI accordingly
                for effect in &result.effects {
                    if let glitch_bomb::game::GameEffect::RoundEffect(round_effect) = effect {
                        if let glitch_bomb::round::RoundEffect::LevelEffect(level_effect) = round_effect {
                            match level_effect {
                                glitch_bomb::level::LevelEffect::OrbDrawn(orb_instance) => {
                                    // Get the draw record from the level state if available
                                    if let GamePhase::RoundInProgress(ref round_state) = result.new_state.phase {
                                        if let RoundPhase::PlayingLevel(ref play_state) = round_state.round_state.phase {
                                            if let LevelPhase::Drawing(ref draw_state) = play_state.level_state.phase {
                                                if let Some(record) = draw_state.draw_history.last() {
                                                    _last_draw.set(Some(record.clone()));
                                                    // Add to point history
                                                    point_history.write().push(PointHistoryEntry {
                                                        points: record.points_after.value(),
                                                        cumulative_cost: *cumulative_cost.read(),
                                                        action: format!("{:?}", orb_instance.orb),
                                                    });
                                                }
                                            } else if let LevelPhase::MilestoneReached(ref ms_state) = play_state.level_state.phase {
                                                if let Some(record) = ms_state.draw_history.last() {
                                                    _last_draw.set(Some(record.clone()));
                                                    point_history.write().push(PointHistoryEntry {
                                                        points: record.points_after.value(),
                                                        cumulative_cost: *cumulative_cost.read(),
                                                        action: format!("{:?}", orb_instance.orb),
                                                    });
                                                }
                                            } else if let LevelPhase::Dead(ref dead_state) = play_state.level_state.phase {
                                                if let Some(record) = dead_state.draw_history.last() {
                                                    _last_draw.set(Some(record.clone()));
                                                }
                                                // Trigger shake and red flash on death
                                                is_shaking.set(true);
                                                show_red_flash.set(true);
                                            }
                                        }
                                    }
                                    // Log the orb pull
                                    let orb_name = format!("{:?}", orb_instance.orb);
                                    add_log(LogEntryType::OrbPulled, format!("Drew: {}", orb_name), "log-points");
                                }
                                glitch_bomb::level::LevelEffect::DamageTaken(dmg) => {
                                    add_log(LogEntryType::GameEvent, format!("Took {} damage!", dmg), "log-bomb");
                                    is_shaking.set(true);
                                    show_red_flash.set(true);
                                }
                                glitch_bomb::level::LevelEffect::PointsEarned(pts) => {
                                    add_log(LogEntryType::OrbPulled, format!("+{} points", pts), "log-points");
                                    animation_color.set(AnimationColor::Increase);
                                }
                                glitch_bomb::level::LevelEffect::MultiplierIncreased(mult) => {
                                    add_log(LogEntryType::OrbPulled, format!("Multiplier +{:.1}x", mult), "log-multiplier");
                                }
                                glitch_bomb::level::LevelEffect::HealthRestored(heal) => {
                                    add_log(LogEntryType::OrbPulled, format!("+{} health", heal), "log-health");
                                }
                                glitch_bomb::level::LevelEffect::PlayerDied { .. } => {
                                    add_log(LogEntryType::GameEvent, "You died!".to_string(), "log-error");
                                    is_shaking.set(true);
                                    show_red_flash.set(true);
                                }
                                glitch_bomb::level::LevelEffect::MilestoneReached { points, .. } => {
                                    add_log(LogEntryType::LevelChange, format!("Milestone reached! {} points", points), "log-advance");
                                }
                                _ => {}
                            }
                        }
                    }
                }
                game_state.set(result.new_state);
            }
            Err(e) => {
                add_log(LogEntryType::System, format!("Error: {:?}", e), "log-error");
            }
        }
    };

    // Extract current game state information
    let current_state = game_state.read();
    let _summary = get_full_summary(&current_state);
    
    // Determine phase and available actions
    let (phase_ui, can_start, can_pull, can_cash_out, can_enter_shop, can_proceed) = match &current_state.phase {
        GamePhase::Ready => (GamePhaseUI::Menu, true, false, false, false, false),
        GamePhase::RoundInProgress(round_state) => {
            match &round_state.round_state.phase {
                RoundPhase::AwaitingStart(await_state) => {
                    (GamePhaseUI::Menu, await_state.can_afford, false, false, false, false)
                }
                RoundPhase::PlayingLevel(play_state) => {
                    let at_milestone = matches!(play_state.level_state.phase, LevelPhase::MilestoneReached(_));
                    let can_draw = matches!(play_state.level_state.phase, LevelPhase::Drawing(_));
                    let is_dead = matches!(play_state.level_state.phase, LevelPhase::Dead(_));
                    let is_depleted = matches!(play_state.level_state.phase, LevelPhase::BagDepleted(_));
                    
                    if at_milestone {
                        (GamePhaseUI::Confirmation, false, false, true, true, false)
                    } else if is_dead || is_depleted {
                        (GamePhaseUI::GameOver, false, false, false, false, false)
                    } else {
                        (GamePhaseUI::Level, false, can_draw, false, false, false)
                    }
                }
                RoundPhase::Shopping(shop_state) => {
                    let can_afford_next = current_state.moon_rocks.value() >= shop_state.next_level_cost;
                    (GamePhaseUI::Marketplace, false, false, false, false, can_afford_next)
                }
                RoundPhase::Completed(_) | RoundPhase::Lost(_) | RoundPhase::ForcedCashOut(_) => {
                    (GamePhaseUI::GameOver, true, false, false, false, false)
                }
            }
        }
        GamePhase::BetweenRounds(_) => (GamePhaseUI::Menu, true, false, false, false, false),
        GamePhase::GameOver(_) => (GamePhaseUI::Victory, true, false, false, false, false),
        GamePhase::Bankrupt(_) => (GamePhaseUI::GameOver, true, false, false, false, false),
    };

    // Extract stats from current state
    let (chips, multiplier, level, points, milestone, health) = extract_stats(&current_state);
    
    // Build category stats for orb bag display
    let category_stats = build_category_stats(&current_state);
    let total_available: usize = category_stats.iter().map(|s| s.available).sum();
    
    // Build shop items
    let shop_items = build_shop_items(&current_state, chips);
    
    // Entry cost and next level cost
    let (entry_cost, next_level_cost) = get_costs(&current_state);

    // State values for rendering
    let moon_rocks = current_state.moon_rocks.value();
    let can_reset = !matches!(current_state.phase, GamePhase::Ready);
    let current_active_tab = *active_tab.read();
    let current_content_panel = *content_panel.read();
    let current_animation_color = *animation_color.read();
    let current_cumulative_cost = *cumulative_cost.read();
    let current_showing_confirmation = *showing_confirmation.read();
    let is_shop_open = phase_ui == GamePhaseUI::Marketplace || phase_ui == GamePhaseUI::Confirmation;

    // Clone dispatch_action for each handler
    let mut dispatch_start = dispatch_action.clone();
    let mut dispatch_pull = dispatch_action.clone();
    let mut dispatch_cash_out = dispatch_action.clone();
    let mut dispatch_enter_shop = dispatch_action.clone();
    let mut dispatch_next_level = dispatch_action.clone();

    let container_class = if *is_shaking.read() {
        "game-container shake"
    } else {
        "game-container"
    };

    rsx! {
        style { {GAME_STYLES} }
        div { class: "{container_class}",
            // Header
            GlitchHeader {
                moon_rocks: moon_rocks,
                animation_color: current_animation_color,
                can_reset: can_reset,
                on_skip_to_victory: move |_| {},
                on_reset: move |_| {
                    game_state.set(GameState::new());
                    log_entries.write().clear();
                    point_history.write().clear();
                    is_shaking.set(false);
                    show_red_flash.set(false);
                    animation_color.set(AnimationColor::Neutral);
                    cumulative_cost.set(0);
                },
            }
            
            // Player stats
            PlayerStatsSection {
                chips: chips,
                multiplier: multiplier,
                level: level,
                points: points,
                milestone: milestone,
                health: health,
            }
            
            // Main content panel
            div { class: "content-panel",
                match current_content_panel {
                    ContentPanel::MatrixWarning => rsx! {
                        MatrixDisarrayWarning {
                            player_points: points,
                            on_accept: move |_| {
                                content_panel.set(ContentPanel::Profit);
                            },
                            on_cache_out: move |_| {
                                showing_confirmation.set(true);
                                content_panel.set(ContentPanel::CashOutConfirmation);
                            },
                        }
                    },
                    ContentPanel::CashOutConfirmation => rsx! {
                        CashOutConfirmation {
                            points: points,
                            phase: CashOutPhase::Level,
                            on_confirm: move |_| {
                                showing_confirmation.set(false);
                                content_panel.set(ContentPanel::Profit);
                                dispatch_cash_out(GameAction::RoundAction(RoundAction::LevelAction(LevelAction::CashOut)));
                            },
                            on_cancel: move |_| {
                                showing_confirmation.set(false);
                                content_panel.set(ContentPanel::Profit);
                            },
                        }
                    },
                    ContentPanel::Profit => rsx! {
                        ProfitLossPanel {
                            points: points,
                            cumulative_cost: current_cumulative_cost,
                            point_history: point_history.read().clone(),
                            milestone: milestone,
                        }
                    },
                    ContentPanel::Probability => rsx! {
                        OrbBagSection {
                            is_active: phase_ui == GamePhaseUI::Level || phase_ui == GamePhaseUI::Confirmation,
                            total_available: total_available,
                            category_stats: category_stats.clone(),
                            hover_hint: None,
                            on_orb_hover: move |_| {},
                            on_orb_leave: move |_| {},
                        }
                    },
                    ContentPanel::Log => rsx! {
                        GameLogSection {
                            log_entries: log_entries.read().clone(),
                        }
                    },
                    ContentPanel::Shop => rsx! {
                        MarketplaceView {
                            is_open: is_shop_open,
                            chips: chips,
                            items: shop_items.clone(),
                            is_level_complete: phase_ui == GamePhaseUI::Confirmation,
                            on_purchase: move |item_id: String| {
                                if let Some(shop_item_id) = parse_shop_item_id(&item_id) {
                                    let action = GameAction::RoundAction(RoundAction::ShopPurchase(shop_item_id));
                                    let current = game_state.read().clone();
                                    if let Ok(result) = glitch_bomb::game::apply_action(current, action) {
                                        game_state.set(result.new_state);
                                        add_log(LogEntryType::ShopPurchase, format!("Purchased: {}", item_id), "log-chips");
                                    }
                                }
                            },
                            glowing_item_id: None,
                            buttons_cooldown: false,
                        }
                    },
                }
            }
            
            // Tab selector
            TabViewSelector {
                active_tab: current_active_tab,
                on_tab_change: move |tab: ActiveTab| {
                    active_tab.set(tab);
                    content_panel.set(match tab {
                        ActiveTab::Profit => ContentPanel::Profit,
                        ActiveTab::Probability => ContentPanel::Probability,
                        ActiveTab::Log => ContentPanel::Log,
                        ActiveTab::Shop => ContentPanel::Shop,
                    });
                },
                disabled: current_showing_confirmation,
            }
            
            // Action buttons
            ActionButtons {
                phase: phase_ui,
                buttons_cooldown: false,
                showing_confirmation: current_showing_confirmation,
                can_start_game: can_start,
                can_pull_orb: can_pull,
                can_cash_out: can_cash_out,
                can_enter_shop: can_enter_shop,
                can_proceed: can_proceed,
                current_points: points,
                entry_cost: entry_cost,
                next_level_cost: next_level_cost,
                glowing_button_id: None,
                on_start_game: move |_| {
                    let phase = game_state.read().phase.clone();
                    match phase {
                        GamePhase::Ready => dispatch_start(GameAction::StartGame),
                        GamePhase::RoundInProgress(rs) => {
                            if matches!(rs.round_state.phase, RoundPhase::AwaitingStart(_)) {
                                dispatch_start(GameAction::RoundAction(RoundAction::StartRound));
                            } else if matches!(rs.round_state.phase, RoundPhase::Completed(_) | RoundPhase::Lost(_) | RoundPhase::ForcedCashOut(_)) {
                                dispatch_start(GameAction::StartNextRound);
                            }
                        }
                        GamePhase::BetweenRounds(_) => dispatch_start(GameAction::StartNextRound),
                        GamePhase::GameOver(_) | GamePhase::Bankrupt(_) => {
                            game_state.set(GameState::new());
                            log_entries.write().clear();
                            point_history.write().clear();
                            cumulative_cost.set(0);
                        }
                    }
                },
                on_pull_orb: move |_| {
                    dispatch_pull(GameAction::RoundAction(RoundAction::LevelAction(LevelAction::DrawOrb)));
                    is_shaking.set(false);
                    show_red_flash.set(false);
                },
                on_cash_out: move |_| {
                    showing_confirmation.set(true);
                    content_panel.set(ContentPanel::CashOutConfirmation);
                },
                on_enter_shop: move |_| {
                    dispatch_enter_shop(GameAction::RoundAction(RoundAction::LevelAction(LevelAction::Continue)));
                },
                on_next_level: move |_| {
                    let next_level_cost_opt = {
                        let state = game_state.read();
                        if let GamePhase::RoundInProgress(round_state) = &state.phase {
                            if let RoundPhase::Shopping(shop_state) = &round_state.round_state.phase {
                                Some(shop_state.next_level_cost)
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    };
                    if let Some(cost) = next_level_cost_opt {
                        let current = *cumulative_cost.read();
                        cumulative_cost.set(current + cost);
                    }
                    dispatch_next_level(GameAction::RoundAction(RoundAction::ExitShop));
                    point_history.write().clear();
                },
            }
            
            // Red flash overlay
            if *show_red_flash.read() {
                div { class: "red-flash-overlay" }
            }
        }
    }
}

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

fn get_timestamp() -> String {
    "00:00".to_string()
}

fn extract_stats(state: &GameState) -> (u32, f64, u8, u32, u32, u8) {
    match &state.phase {
        GamePhase::RoundInProgress(round_state) => {
            match &round_state.round_state.phase {
                RoundPhase::PlayingLevel(play_state) => {
                    let level_num = play_state.level_state.level_number.value();
                    match &play_state.level_state.phase {
                        LevelPhase::Drawing(draw_state) => (
                            play_state.round_chips.value(),
                            draw_state.multiplier.value(),
                            level_num,
                            draw_state.points.value(),
                            draw_state.milestone,
                            draw_state.health.value(),
                        ),
                        LevelPhase::MilestoneReached(ms_state) => (
                            play_state.round_chips.value(),
                            ms_state.final_multiplier.value(),
                            level_num,
                            ms_state.final_points.value(),
                            ms_state.milestone,
                            ms_state.final_health.value(),
                        ),
                        LevelPhase::Dead(dead_state) => (
                            play_state.round_chips.value(),
                            1.0,
                            level_num,
                            dead_state.points_at_death.value(),
                            play_state.level_state.level_number.milestone(),
                            0,
                        ),
                        LevelPhase::BagDepleted(depleted_state) => (
                            play_state.round_chips.value(),
                            1.0,
                            level_num,
                            depleted_state.final_points.value(),
                            depleted_state.milestone,
                            depleted_state.final_health.value(),
                        ),
                    }
                }
                RoundPhase::Shopping(shop_state) => (
                    shop_state.available_chips.value(),
                    1.0,
                    shop_state.next_level.value(),
                    0,
                    0,
                    5,
                ),
                _ => (0, 1.0, 1, 0, 0, 5),
            }
        }
        _ => (0, 1.0, 1, 0, 0, 5),
    }
}

fn build_category_stats(state: &GameState) -> Vec<CategoryStats> {
    let mut stats = vec![
        CategoryStats {
            category: OrbCategory::Bomb,
            available: 0,
            total: 0,
            orbs: vec![],
        },
        CategoryStats {
            category: OrbCategory::Health,
            available: 0,
            total: 0,
            orbs: vec![],
        },
        CategoryStats {
            category: OrbCategory::Points,
            available: 0,
            total: 0,
            orbs: vec![],
        },
        CategoryStats {
            category: OrbCategory::Mult,
            available: 0,
            total: 0,
            orbs: vec![],
        },
        CategoryStats {
            category: OrbCategory::Special,
            available: 0,
            total: 0,
            orbs: vec![],
        },
    ];

    if let GamePhase::RoundInProgress(round_state) = &state.phase {
        if let RoundPhase::PlayingLevel(play_state) = &round_state.round_state.phase {
            let bag = match &play_state.level_state.phase {
                LevelPhase::Drawing(draw_state) => Some(&draw_state.bag),
                LevelPhase::MilestoneReached(ms_state) => Some(&ms_state.remaining_bag),
                _ => None,
            };
            
            if let Some(bag) = bag {
                for orb_instance in bag.peek_all() {
                    let (idx, orb_type, value) = match orb_instance.orb {
                        glitch_bomb::orb::Orb::Bomb(dmg) => (0, OrbTypeUI::Bomb, dmg as u32),
                        glitch_bomb::orb::Orb::Health(h) => (1, OrbTypeUI::Health, h as u32),
                        glitch_bomb::orb::Orb::Point(p) => (2, OrbTypeUI::Point, p as u32),
                        glitch_bomb::orb::Orb::Multiplier(m) => (3, OrbTypeUI::Multiplier, (m * 10.0) as u32),
                        glitch_bomb::orb::Orb::GlitchChips(c) => (4, OrbTypeUI::Chips, c),
                        glitch_bomb::orb::Orb::MoonRocks(m) => (4, OrbTypeUI::MoonRocks, m),
                        glitch_bomb::orb::Orb::PointsPerAnyOrb(p) => (2, OrbTypeUI::PointsPerAnyOrb, p as u32),
                        glitch_bomb::orb::Orb::PointsPerBombPulled(p) => (2, OrbTypeUI::PointsPerBombPulled, p as u32),
                    };
                    stats[idx].available += 1;
                    stats[idx].total += 1;
                    stats[idx].orbs.push(OrbDisplayData {
                        orb_type,
                        amount: value,
                        is_consumed: false,
                    });
                }
            }
        }
    }

    stats
}

fn build_shop_items(state: &GameState, current_chips: u32) -> Vec<ShopItemData> {
    let mut items = Vec::new();
    
    if let GamePhase::RoundInProgress(round_state) = &state.phase {
        if let RoundPhase::Shopping(_) = &round_state.round_state.phase {
            let priced_items = round_state.round_state.shop_state.get_priced_items();
            for priced in priced_items.iter().take(6) {
                let orb_display = create_orb_display_info(&priced.item.orb);
                items.push(ShopItemData {
                    id: format!("{}", priced.item.id.0),
                    name: priced.item.name.to_string(),
                    tier: match priced.item.tier {
                        glitch_bomb::shop::ShopTier::Common => ShopTierUI::Common,
                        glitch_bomb::shop::ShopTier::Rare => ShopTierUI::Rare,
                        glitch_bomb::shop::ShopTier::Cosmic => ShopTierUI::Cosmic,
                    },
                    current_cost: priced.current_price,
                    base_cost: priced.item.base_cost,
                    purchase_count: priced.times_purchased,
                    orb_display: Some(orb_display),
                    is_available: true,
                    can_purchase: current_chips >= priced.current_price,
                });
            }
        }
    }
    
    // Fill remaining slots with placeholder items
    while items.len() < 6 {
        items.push(ShopItemData {
            id: format!("placeholder_{}", items.len()),
            name: String::new(),
            tier: ShopTierUI::Common,
            current_cost: 0,
            base_cost: 0,
            purchase_count: 0,
            orb_display: None,
            is_available: false,
            can_purchase: false,
        });
    }
    
    items
}

fn create_orb_display_info(orb: &glitch_bomb::orb::Orb) -> OrbDisplayInfo {
    match orb {
        glitch_bomb::orb::Orb::Point(p) => OrbDisplayInfo {
            icon: "⭐".to_string(),
            text: format!("+{}", p),
            color_class: "points".to_string(),
            border_class: "points".to_string(),
            is_chip_orb: false,
        },
        glitch_bomb::orb::Orb::Health(h) => OrbDisplayInfo {
            icon: "❤️".to_string(),
            text: format!("+{}", h),
            color_class: "health".to_string(),
            border_class: "health".to_string(),
            is_chip_orb: false,
        },
        glitch_bomb::orb::Orb::Multiplier(m) => OrbDisplayInfo {
            icon: "✖️".to_string(),
            text: format!("+{:.1}x", m),
            color_class: "mult".to_string(),
            border_class: "mult".to_string(),
            is_chip_orb: false,
        },
        glitch_bomb::orb::Orb::GlitchChips(c) => OrbDisplayInfo {
            icon: "💎".to_string(),
            text: format!("+{}", c),
            color_class: "special".to_string(),
            border_class: "special".to_string(),
            is_chip_orb: true,
        },
        glitch_bomb::orb::Orb::MoonRocks(m) => OrbDisplayInfo {
            icon: "🌙".to_string(),
            text: format!("+{}", m),
            color_class: "special".to_string(),
            border_class: "special".to_string(),
            is_chip_orb: false,
        },
        glitch_bomb::orb::Orb::Bomb(d) => OrbDisplayInfo {
            icon: "💣".to_string(),
            text: format!("-{}", d),
            color_class: "bomb".to_string(),
            border_class: "bomb".to_string(),
            is_chip_orb: false,
        },
        glitch_bomb::orb::Orb::PointsPerAnyOrb(p) => OrbDisplayInfo {
            icon: "🔮".to_string(),
            text: format!("+{}/orb", p),
            color_class: "points".to_string(),
            border_class: "points".to_string(),
            is_chip_orb: false,
        },
        glitch_bomb::orb::Orb::PointsPerBombPulled(p) => OrbDisplayInfo {
            icon: "🎯".to_string(),
            text: format!("+{}/bomb", p),
            color_class: "points".to_string(),
            border_class: "points".to_string(),
            is_chip_orb: false,
        },
    }
}

fn get_costs(state: &GameState) -> (u32, u32) {
    match &state.phase {
        GamePhase::RoundInProgress(round_state) => {
            match &round_state.round_state.phase {
                RoundPhase::AwaitingStart(await_state) => {
                    (await_state.entry_cost, await_state.entry_cost)
                }
                RoundPhase::Shopping(shop_state) => {
                    (0, shop_state.next_level_cost)
                }
                _ => (0, 0),
            }
        }
        _ => (glitch_bomb::config::LEVEL_ENTRY_COSTS[0], glitch_bomb::config::LEVEL_ENTRY_COSTS[0]),
    }
}

fn parse_shop_item_id(id: &str) -> Option<ShopItemId> {
    id.parse::<u8>().ok().map(ShopItemId::new)
}
