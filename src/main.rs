//! Glitch Bomb - Dioxus Frontend
//!
//! A fully interactive web frontend for the Glitch Bomb game.

#![allow(non_snake_case)]

use dioxus::prelude::*;
use glitch_bomb::game::{GamePhase, GameState, GameAction, get_full_summary};
use glitch_bomb::level::{LevelPhase, LevelAction, DrawRecord};
use glitch_bomb::round::{RoundPhase, RoundAction};
use glitch_bomb::shop::{ShopItemId, ShopTier, PricedShopItem};
use glitch_bomb::orb::Orb;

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
    let mut last_draw: Signal<Option<DrawRecord>> = use_signal(|| None);
    // Message log for feedback
    let mut messages: Signal<Vec<String>> = use_signal(Vec::new);

    // Helper to add a message
    let mut add_message = move |msg: String| {
        messages.write().push(msg);
        // Keep only last 5 messages
        if messages.read().len() > 5 {
            messages.write().remove(0);
        }
    };

    // Dispatch game action
    let mut dispatch_action = move |action: GameAction| {
        let current_state = game_state.read().clone();
        match glitch_bomb::game::apply_action(current_state, action.clone()) {
            Ok(result) => {
                // Extract last draw if available
                for effect in &result.effects {
                    if let glitch_bomb::game::GameEffect::RoundEffect(round_effect) = effect {
                        if let glitch_bomb::round::RoundEffect::LevelEffect(level_effect) = round_effect {
                            if let glitch_bomb::level::LevelEffect::OrbDrawn(_orb_instance) = level_effect {
                                // Get the draw record from the level state if available
                                if let GamePhase::RoundInProgress(ref round_state) = result.new_state.phase {
                                    if let RoundPhase::PlayingLevel(ref play_state) = round_state.round_state.phase {
                                        if let LevelPhase::Drawing(ref draw_state) = play_state.level_state.phase {
                                            if let Some(record) = draw_state.draw_history.last() {
                                                last_draw.set(Some(record.clone()));
                                            }
                                        } else if let LevelPhase::MilestoneReached(ref ms_state) = play_state.level_state.phase {
                                            if let Some(record) = ms_state.draw_history.last() {
                                                last_draw.set(Some(record.clone()));
                                            }
                                        } else if let LevelPhase::Dead(ref dead_state) = play_state.level_state.phase {
                                            if let Some(record) = dead_state.draw_history.last() {
                                                last_draw.set(Some(record.clone()));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                game_state.set(result.new_state);
            }
            Err(e) => {
                add_message(format!("Error: {:?}", e));
            }
        }
    };

    let current_state = game_state.read();
    let summary = get_full_summary(&current_state);

    rsx! {
        style { {GAME_STYLES} }
        div { class: "game-container",
            // Header with game info
            Header {
                moon_rocks: current_state.moon_rocks.value(),
                round: summary.game_summary.current_round,
                phase: summary.game_summary.phase_name,
            }

            // Main game content based on phase
            div { class: "game-content",
                match &current_state.phase {
                    GamePhase::Ready => rsx! {
                        StartScreen { on_start: move |_| dispatch_action(GameAction::StartGame) }
                    },
                    GamePhase::RoundInProgress(round_state) => {
                        match &round_state.round_state.phase {
                            RoundPhase::AwaitingStart(await_state) => rsx! {
                                RoundStartScreen {
                                    entry_cost: await_state.entry_cost,
                                    can_afford: await_state.can_afford,
                                    on_start: move |_| dispatch_action(GameAction::RoundAction(RoundAction::StartRound)),
                                }
                            },
                            RoundPhase::PlayingLevel(play_state) => rsx! {
                                LevelView {
                                    level_state: play_state.level_state.clone(),
                                    round_chips: play_state.round_chips.value(),
                                    last_draw: last_draw.read().clone(),
                                    on_draw: move |_| dispatch_action(GameAction::RoundAction(RoundAction::LevelAction(LevelAction::DrawOrb))),
                                    on_cash_out: move |_| dispatch_action(GameAction::RoundAction(RoundAction::LevelAction(LevelAction::CashOut))),
                                    on_continue: move |_| dispatch_action(GameAction::RoundAction(RoundAction::LevelAction(LevelAction::Continue))),
                                }
                            },
                            RoundPhase::Shopping(shop_state) => rsx! {
                                ShopView {
                                    shop_state: round_state.round_state.shop_state.clone(),
                                    available_chips: shop_state.available_chips.value(),
                                    next_level: shop_state.next_level.value(),
                                    next_level_cost: shop_state.next_level_cost,
                                    moon_rocks: current_state.moon_rocks.value(),
                                    on_purchase: move |item_id: ShopItemId| dispatch_action(GameAction::RoundAction(RoundAction::ShopPurchase(item_id))),
                                    on_exit: move |_| dispatch_action(GameAction::RoundAction(RoundAction::ExitShop)),
                                }
                            },
                            RoundPhase::Completed(completed_state) => rsx! {
                                RoundCompleteScreen {
                                    level: completed_state.cash_out_level.value(),
                                    moon_rocks_earned: completed_state.total_moon_rocks_earned.value(),
                                    net: completed_state.net_moon_rocks,
                                    is_final_round: round_state.round_state.round_number.is_final(),
                                    on_next: move |_| dispatch_action(GameAction::StartNextRound),
                                }
                            },
                            RoundPhase::Lost(lost_state) => rsx! {
                                RoundLostScreen {
                                    level: lost_state.loss_level.value(),
                                    reason: format!("{:?}", lost_state.reason),
                                    net: lost_state.net_moon_rocks,
                                    is_final_round: round_state.round_state.round_number.is_final(),
                                    on_next: move |_| dispatch_action(GameAction::StartNextRound),
                                }
                            },
                            RoundPhase::ForcedCashOut(forced_state) => rsx! {
                                RoundCompleteScreen {
                                    level: forced_state.cash_out_level.value(),
                                    moon_rocks_earned: forced_state.total_moon_rocks_earned.value(),
                                    net: forced_state.net_moon_rocks,
                                    is_final_round: round_state.round_state.round_number.is_final(),
                                    on_next: move |_| dispatch_action(GameAction::StartNextRound),
                                }
                            },
                        }
                    },
                    GamePhase::BetweenRounds(between_state) => rsx! {
                        BetweenRoundsScreen {
                            completed_round: between_state.completed_round.value(),
                            next_round: between_state.next_round.value(),
                            moon_rocks: between_state.current_moon_rocks.value(),
                            on_start: move |_| dispatch_action(GameAction::StartNextRound),
                        }
                    },
                    GamePhase::GameOver(game_over_state) => rsx! {
                        GameOverScreen {
                            final_score: game_over_state.final_score.value(),
                            stats: game_over_state.game_stats.clone(),
                            is_eligible: true,
                            on_restart: move |_| game_state.set(GameState::new()),
                        }
                    },
                    GamePhase::Bankrupt(bankrupt_state) => rsx! {
                        GameOverScreen {
                            final_score: bankrupt_state.final_moon_rocks.value(),
                            stats: bankrupt_state.game_stats.clone(),
                            is_eligible: false,
                            on_restart: move |_| game_state.set(GameState::new()),
                        }
                    },
                }
            }

            // Message log
            if !messages.read().is_empty() {
                div { class: "message-log",
                    for msg in messages.read().iter() {
                        div { class: "message", "{msg}" }
                    }
                }
            }
        }
    }
}

// =============================================================================
// HEADER COMPONENT
// =============================================================================

#[component]
fn Header(moon_rocks: u32, round: u8, phase: &'static str) -> Element {
    rsx! {
        header { class: "game-header",
            div { class: "header-left",
                h1 { class: "game-title", "GLITCH_BOMB" }
            }
            div { class: "header-center",
                if round > 0 {
                    span { class: "round-indicator", "R{round}/5" }
                }
            }
            div { class: "header-right",
                div { class: "moon-rocks",
                    span { class: "moon-rocks-value", "MR:{moon_rocks}" }
                }
            }
        }
    }
}

// =============================================================================
// START SCREEN
// =============================================================================

#[component]
fn StartScreen(on_start: EventHandler<()>) -> Element {
    rsx! {
        div { class: "start-screen",
            div { class: "start-content",
                h2 { "GLITCH BOMB" }
                div { class: "rules-summary",
                    h3 { "RULES" }
                    ul {
                        li { "Draw orbs from bag to earn points" }
                        li { "Reach milestone: cash out or continue" }
                        li { "Bombs deal damage and end round" }
                        li { "Complete 5 rounds to win" }
                        li { "Final Moon Rocks = Score" }
                    }
                }
                div { class: "starting-info",
                    p { "START: 1000 Moon Rocks" }
                }
                button {
                    class: "btn btn-primary btn-large",
                    onclick: move |_| on_start.call(()),
                    "START"
                }
            }
        }
    }
}

// =============================================================================
// ROUND START SCREEN
// =============================================================================

#[component]
fn RoundStartScreen(entry_cost: u32, can_afford: bool, on_start: EventHandler<()>) -> Element {
    rsx! {
        div { class: "round-start-screen",
            h2 { "ROUND START" }
            p { "LEVEL 1 ENTRY: {entry_cost} MR" }
            if can_afford {
                button {
                    class: "btn btn-primary",
                    onclick: move |_| on_start.call(()),
                    "START"
                }
            } else {
                p { class: "error", "INSUFFICIENT FUNDS" }
            }
        }
    }
}

// =============================================================================
// LEVEL VIEW - Main gameplay
// =============================================================================

#[component]
fn LevelView(
    level_state: glitch_bomb::level::LevelState,
    round_chips: u32,
    last_draw: Option<DrawRecord>,
    on_draw: EventHandler<()>,
    on_cash_out: EventHandler<()>,
    on_continue: EventHandler<()>,
) -> Element {
    let level_num = level_state.level_number.value();
    
    // Extract state based on phase
    let (points, health, multiplier, orbs_remaining, milestone, can_draw, at_milestone, is_dead, is_depleted) = match &level_state.phase {
        LevelPhase::Drawing(state) => (
            state.points.value(),
            state.health.value(),
            state.multiplier.value(),
            state.bag.len(),
            state.milestone,
            !state.bag_empty(),
            false,
            false,
            false,
        ),
        LevelPhase::MilestoneReached(state) => (
            state.final_points.value(),
            state.final_health.value(),
            state.final_multiplier.value(),
            state.remaining_bag.len(),
            state.milestone,
            false,
            true,
            false,
            false,
        ),
        LevelPhase::Dead(state) => (
            state.points_at_death.value(),
            0,
            1.0,
            0,
            level_state.level_number.milestone(),
            false,
            false,
            true,
            false,
        ),
        LevelPhase::BagDepleted(state) => (
            state.final_points.value(),
            state.final_health.value(),
            1.0,
            0,
            state.milestone,
            false,
            false,
            false,
            true,
        ),
    };

    let progress_pct = ((points as f64 / milestone as f64) * 100.0).min(100.0);
    let is_final_level = level_state.level_number.is_final();

    rsx! {
        div { class: "level-view",
            // Level info header
            div { class: "level-header",
                h2 { "LEVEL {level_num}" }
                div { class: "level-stats-row",
                    div { class: "stat",
                        span { class: "stat-label", "CHIPS:" }
                        span { class: "stat-value chips", "{round_chips}" }
                    }
                }
            }

            // Main stats grid - Data focused
            div { class: "stats-grid",
                div { class: "stat-card points",
                    div { class: "stat-label", "POINTS" }
                    div { class: "stat-value", "{points}/{milestone}" }
                    div { class: "progress-bar",
                        div { 
                            class: "progress-fill",
                            style: "width: {progress_pct}%",
                        }
                    }
                }
                div { class: "stat-card health",
                    div { class: "stat-label", "HEALTH" }
                    div { class: "stat-value", "{health}/5" }
                    HealthBar { current: health, max: 5 }
                }
                div { class: "stat-card multiplier",
                    div { class: "stat-label", "MULT" }
                    div { class: "stat-value", "{multiplier:.1}x" }
                }
                div { class: "stat-card orbs",
                    div { class: "stat-label", "ORBS" }
                    div { class: "stat-value", "{orbs_remaining}" }
                }
            }

            // Last drawn orb display - Data focused
            if let Some(draw) = last_draw {
                div { class: "last-draw",
                    h3 { "LAST DRAW" }
                    OrbDisplay { orb: draw.orb.orb }
                    div { class: "draw-result",
                        "PTS: {draw.points_after.value()} | HP: {draw.health_after.value()} | MULT: {draw.multiplier_after.value():.1}x"
                    }
                }
            }

            // Action buttons
            div { class: "action-buttons",
                if is_dead {
                    div { class: "game-over-message death",
                        h3 { "DEAD" }
                        p { "Health 0 - Round Lost" }
                    }
                } else if is_depleted {
                    div { class: "game-over-message depleted",
                        h3 { "BAG EMPTY" }
                        p { "No orbs left - Round Lost" }
                    }
                } else if at_milestone {
                    div { class: "milestone-reached",
                        h3 { "MILESTONE!" }
                        p { "EARNED: {points} PTS" }
                        div { class: "milestone-choices",
                            div { class: "choice-card cash-out",
                                h4 { "CASH OUT" }
                                p { "Convert to Moon Rocks" }
                                p { class: "reward", "+{points} MR" }
                                button {
                                    class: "btn btn-success",
                                    onclick: move |_| on_cash_out.call(()),
                                    "CASH OUT"
                                }
                            }
                            if !is_final_level {
                                div { class: "choice-card continue",
                                    h4 { "CONTINUE" }
                                    p { "Convert to Chips" }
                                    p { class: "reward", "+{points} CHIPS" }
                                    button {
                                        class: "btn btn-primary",
                                        onclick: move |_| on_continue.call(()),
                                        "CONTINUE"
                                    }
                                }
                            } else {
                                div { class: "choice-card continue disabled",
                                    h4 { "FINAL LEVEL" }
                                    p { "Must cash out (Level 7)" }
                                }
                            }
                        }
                    }
                } else if can_draw {
                    button {
                        class: "btn btn-primary btn-large draw-btn",
                        onclick: move |_| on_draw.call(()),
                        "DRAW"
                    }
                }
            }
        }
    }
}

// =============================================================================
// HEALTH BAR COMPONENT
// =============================================================================

#[component]
fn HealthBar(current: u8, max: u8) -> Element {
    rsx! {
        div { class: "health-bar",
            for i in 0..max {
                div { 
                    class: if i < current { "health-pip filled" } else { "health-pip empty" },
                }
            }
        }
    }
}

// =============================================================================
// ORB DISPLAY COMPONENT
// =============================================================================

#[component]
fn OrbDisplay(orb: Orb) -> Element {
    let (class_name, label, value) = match orb {
        Orb::Bomb(dmg) => ("orb bomb", "BOMB", format!("-{} HP", dmg)),
        Orb::Point(pts) => ("orb point", "PTS", format!("+{}", pts)),
        Orb::Health(heal) => ("orb health", "HP", format!("+{}", heal)),
        Orb::Multiplier(mult) => ("orb multiplier", "MULT", format!("+{:.1}x", mult)),
        Orb::PointsPerAnyOrb(val) => ("orb special", "PTS/ORB", format!("{}x", val)),
        Orb::PointsPerBombPulled(val) => ("orb special", "PTS/BOMB", format!("{}x", val)),
        Orb::GlitchChips(chips) => ("orb chips", "CHIPS", format!("+{}", chips)),
        Orb::MoonRocks(rocks) => ("orb moonrocks", "MR", format!("+{}", rocks)),
    };

    rsx! {
        div { class: "{class_name}",
            div { class: "orb-info",
                span { class: "orb-label", "{label}" }
                span { class: "orb-value", "{value}" }
            }
        }
    }
}

// =============================================================================
// SHOP VIEW
// =============================================================================

#[component]
fn ShopView(
    shop_state: glitch_bomb::shop::ShopState,
    available_chips: u32,
    next_level: u8,
    next_level_cost: u32,
    moon_rocks: u32,
    on_purchase: EventHandler<ShopItemId>,
    on_exit: EventHandler<()>,
) -> Element {
    let can_afford_next_level = moon_rocks >= next_level_cost;
    let priced_items = shop_state.get_priced_items();

    rsx! {
        div { class: "shop-view",
            div { class: "shop-header",
                h2 { "SHOP" }
                div { class: "shop-currency",
                    span { class: "chips-display",
                        span { "CHIPS: {available_chips}" }
                    }
                }
            }

            p { class: "shop-hint", "Purchase orbs for future levels" }

            // Shop tiers
            for tier in ShopTier::all() {
                ShopTierSection {
                    tier: tier,
                    items: priced_items.iter()
                        .filter(|item| item.item.tier == tier)
                        .cloned()
                        .collect::<Vec<_>>(),
                    available_chips: available_chips,
                    on_purchase: on_purchase,
                }
            }

            // Exit shop button
            div { class: "shop-footer",
                div { class: "next-level-info",
                    p { "LEVEL: {next_level} | COST: {next_level_cost} MR | HAVE: {moon_rocks} MR" }
                }
                if can_afford_next_level {
                    button {
                        class: "btn btn-primary",
                        onclick: move |_| on_exit.call(()),
                        "START LEVEL {next_level}"
                    }
                } else {
                    div { class: "error",
                        p { "CANNOT AFFORD - Need {next_level_cost}, have {moon_rocks}" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShopTierSection(
    tier: ShopTier,
    items: Vec<PricedShopItem>,
    available_chips: u32,
    on_purchase: EventHandler<ShopItemId>,
) -> Element {
    let tier_class = match tier {
        ShopTier::Common => "tier-common",
        ShopTier::Rare => "tier-rare",
        ShopTier::Cosmic => "tier-cosmic",
    };

    rsx! {
        div { class: "shop-tier {tier_class}",
            h3 { class: "tier-title", "{tier.name()}" }
            div { class: "shop-items",
                for item in items {
                    ShopItemCard {
                        item: item.clone(),
                        can_afford: available_chips >= item.current_price,
                        on_purchase: on_purchase,
                    }
                }
            }
        }
    }
}

#[component]
fn ShopItemCard(
    item: PricedShopItem,
    can_afford: bool,
    on_purchase: EventHandler<ShopItemId>,
) -> Element {
    let item_id = item.item.id;
    
    rsx! {
        div { class: if can_afford { "shop-item" } else { "shop-item disabled" },
            div { class: "item-header",
                span { class: "item-name", "{item.item.name}" }
                span { class: "item-price", "{item.current_price}" }
            }
            p { class: "item-description", "{item.item.description}" }
            if item.times_purchased > 0 {
                p { class: "item-bought", "Bought: {item.times_purchased}x" }
            }
            button {
                class: "btn btn-small",
                disabled: !can_afford,
                onclick: move |_| on_purchase.call(item_id),
                "Buy"
            }
        }
    }
}

// =============================================================================
// ROUND COMPLETE SCREEN
// =============================================================================

#[component]
fn RoundCompleteScreen(
    level: u8,
    moon_rocks_earned: u32,
    net: i32,
    is_final_round: bool,
    on_next: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "round-complete-screen",
            h2 { "ROUND COMPLETE" }
            div { class: "round-summary",
                p { "CASHED OUT: Level {level}" }
                p { class: "earnings", "EARNED: +{moon_rocks_earned} MR" }
                p { class: if net >= 0 { "net positive" } else { "net negative" },
                    "NET: {net:+}"
                }
            }
            if !is_final_round {
                button {
                    class: "btn btn-primary",
                    onclick: move |_| on_next.call(()),
                    "NEXT ROUND"
                }
            }
        }
    }
}

// =============================================================================
// ROUND LOST SCREEN
// =============================================================================

#[component]
fn RoundLostScreen(
    level: u8,
    reason: String,
    net: i32,
    is_final_round: bool,
    on_next: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "round-lost-screen",
            h2 { "ROUND LOST" }
            div { class: "round-summary",
                p { "LOST AT: Level {level}" }
                p { class: "reason", "REASON: {reason}" }
                p { class: "net negative", "NET: {net}" }
            }
            if !is_final_round {
                button {
                    class: "btn btn-primary",
                    onclick: move |_| on_next.call(()),
                    "NEXT ROUND"
                }
            }
        }
    }
}

// =============================================================================
// BETWEEN ROUNDS SCREEN
// =============================================================================

#[component]
fn BetweenRoundsScreen(
    completed_round: u8,
    next_round: u8,
    moon_rocks: u32,
    on_start: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "between-rounds-screen",
            h2 { "ROUND {completed_round} COMPLETE" }
            p { "MOON ROCKS: {moon_rocks} MR" }
            p { "ROUND {next_round}" }
            button {
                class: "btn btn-primary",
                onclick: move |_| on_start.call(()),
                "START"
            }
        }
    }
}

// =============================================================================
// GAME OVER SCREEN
// =============================================================================

#[component]
fn GameOverScreen(
    final_score: u32,
    stats: glitch_bomb::game::GameStats,
    is_eligible: bool,
    on_restart: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "game-over-screen",
            h2 { if is_eligible { "GAME COMPLETE" } else { "BANKRUPT" } }
            
            div { class: "final-score",
                span { class: "score-label", "FINAL SCORE" }
                span { class: "score-value", "{final_score}" }
                span { class: "score-unit", "MOON ROCKS" }
            }

            if is_eligible {
                p { class: "eligible-notice", "LEADERBOARD ELIGIBLE" }
            } else {
                p { class: "ineligible-notice", "NOT ELIGIBLE (BANKRUPT)" }
            }

            div { class: "game-stats",
                h3 { "STATS" }
                div { class: "stats-list",
                    div { class: "stat-row",
                        span { "Rounds:" }
                        span { "{stats.rounds_completed}" }
                    }
                    div { class: "stat-row",
                        span { "Levels:" }
                        span { "{stats.total_levels_completed}" }
                    }
                    div { class: "stat-row",
                        span { "Total Pts:" }
                        span { "{stats.total_points_earned}" }
                    }
                    div { class: "stat-row",
                        span { "Orbs:" }
                        span { "{stats.total_orbs_drawn}" }
                    }
                    div { class: "stat-row",
                        span { "Purchases:" }
                        span { "{stats.total_shop_purchases}" }
                    }
                    div { class: "stat-row",
                        span { "Best Net:" }
                        span { "{stats.best_round_net:+}" }
                    }
                    div { class: "stat-row",
                        span { "Best Pts:" }
                        span { "{stats.best_level_points}" }
                    }
                }
            }

            button {
                class: "btn btn-primary btn-large",
                onclick: move |_| on_restart.call(()),
                "PLAY AGAIN"
            }
        }
    }
}

// =============================================================================
// CSS STYLES
// =============================================================================

const GAME_STYLES: &str = r#"
:root {
    --bg-primary: #000000;
    --bg-secondary: #1a1a1a;
    --bg-card: #2d2d2d;
    --accent-primary: #ffffff;
    --accent-secondary: #cccccc;
    --text-primary: #e0e0e0;
    --text-secondary: #808080;
    --success: #ffffff;
    --warning: #cccccc;
    --danger: #ffffff;
    --chips-color: #b0b0b0;
    --moonrocks-color: #d0d0d0;
    --health-color: #a0a0a0;
    --bomb-color: #606060;
    --point-color: #c0c0c0;
    --mult-color: #909090;
    --border-color: #404040;
}

* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}

body {
    font-family: 'Courier New', 'Courier', monospace;
    background: var(--bg-primary);
    color: var(--text-primary);
    min-height: 100vh;
}

.game-container {
    max-width: 1000px;
    margin: 0 auto;
    padding: 1rem;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
}

/* Header */
.game-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem;
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    margin-bottom: 1rem;
    font-family: 'Courier New', monospace;
}

.game-title {
    font-size: 1.25rem;
    color: var(--text-primary);
    letter-spacing: 1px;
    font-weight: bold;
}

.round-indicator {
    background: transparent;
    padding: 0.5rem 1rem;
    border: 1px solid var(--border-color);
    font-family: 'Courier New', monospace;
}

.moon-rocks {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    background: transparent;
    padding: 0.5rem 1rem;
    border: 1px solid var(--border-color);
}

.moon-rocks-icon {
    font-size: 1rem;
}

.moon-rocks-value {
    font-size: 1rem;
    font-weight: bold;
    color: var(--text-primary);
}

/* Game Content */
.game-content {
    flex: 1;
    display: flex;
    flex-direction: column;
}

/* Buttons */
.btn {
    padding: 0.5rem 1rem;
    border: 1px solid var(--border-color);
    background: var(--bg-secondary);
    cursor: pointer;
    font-size: 0.9rem;
    font-weight: normal;
    transition: background 0.1s;
    font-family: 'Courier New', monospace;
    color: var(--text-primary);
}

.btn:hover:not(:disabled) {
    background: var(--bg-card);
    border-color: var(--text-primary);
}

.btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
}

.btn-primary {
    background: var(--bg-secondary);
    color: var(--text-primary);
}

.btn-success {
    background: var(--bg-secondary);
    color: var(--text-primary);
}

.btn-small {
    padding: 0.4rem 0.8rem;
    font-size: 0.8rem;
}

.btn-large {
    padding: 0.75rem 1.5rem;
    font-size: 1rem;
}

/* Start Screen */
.start-screen {
    display: flex;
    justify-content: center;
    align-items: center;
    flex: 1;
}

.start-content {
    text-align: left;
    background: transparent;
    padding: 2rem;
    border: 1px solid var(--border-color);
    max-width: 600px;
    font-family: 'Courier New', monospace;
}

.start-content h2 {
    color: var(--text-primary);
    margin-bottom: 1rem;
    font-weight: bold;
    font-size: 1.1rem;
}

.game-description {
    color: var(--text-secondary);
    margin-bottom: 1.5rem;
    font-size: 0.9rem;
}

.rules-summary {
    text-align: left;
    background: transparent;
    padding: 1rem;
    border: 1px solid var(--border-color);
    margin-bottom: 1.5rem;
    font-family: 'Courier New', monospace;
}

.rules-summary h3 {
    margin-bottom: 0.5rem;
    color: var(--text-primary);
    font-weight: bold;
    font-size: 0.95rem;
}

.rules-summary ul {
    list-style: none;
    padding-left: 1rem;
}

.rules-summary li {
    padding: 0.25rem 0;
    color: var(--text-secondary);
    font-size: 0.9rem;
}

.rules-summary li::before {
    content: "> ";
    color: var(--text-primary);
    margin-right: 0.25rem;
}

.starting-info {
    margin-bottom: 1.5rem;
    color: var(--text-primary);
    font-weight: normal;
    font-size: 0.9rem;
}

/* Level View */
.level-view {
    background: transparent;
    border: 1px solid var(--border-color);
    padding: 1.5rem;
    font-family: 'Courier New', monospace;
}

.level-header {
    text-align: left;
    margin-bottom: 1.5rem;
    border-bottom: 1px solid var(--border-color);
    padding-bottom: 1rem;
}

.level-header h2 {
    color: var(--text-primary);
    font-size: 1.1rem;
    font-weight: bold;
}

.level-stats-row {
    display: flex;
    justify-content: flex-start;
    gap: 2rem;
    margin-top: 0.5rem;
}

.stat {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.9rem;
}

.stat-label {
    color: var(--text-secondary);
}

.stat-value.chips {
    color: var(--text-primary);
    font-weight: bold;
}

/* Stats Grid */
.stats-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1rem;
    margin-bottom: 1.5rem;
}

.stat-card {
    background: transparent;
    padding: 1rem;
    border: 1px solid var(--border-color);
    text-align: left;
    font-family: 'Courier New', monospace;
}

.stat-card .stat-value {
    font-size: 1.3rem;
    font-weight: bold;
    color: var(--text-primary);
}

.stat-card .stat-label {
    color: var(--text-secondary);
    font-size: 0.8rem;
    text-transform: uppercase;
    margin-top: 0.25rem;
}

.stat-card .stat-sublabel {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-top: 0.25rem;
}

.stat-card.points .stat-value { color: var(--text-primary); }
.stat-card.health .stat-value { color: var(--text-primary); }
.stat-card.multiplier .stat-value { color: var(--text-primary); }
.stat-card.orbs .stat-value { color: var(--text-primary); }

/* Progress Bar */
.progress-bar {
    height: 4px;
    background: var(--border-color);
    margin-top: 0.5rem;
    overflow: hidden;
}

.progress-fill {
    height: 100%;
    background: var(--text-primary);
    transition: width 0.3s ease;
}

/* Health Bar */
.health-bar {
    display: flex;
    justify-content: flex-start;
    gap: 2px;
    margin-top: 0.5rem;
}

.health-pip {
    width: 12px;
    height: 12px;
    border: 1px solid var(--text-primary);
    font-family: 'Courier New', monospace;
}

.health-pip.filled {
    background: var(--text-primary);
}

.health-pip.empty {
    background: transparent;
}

/* Orb Display */
.orb {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    border: 1px solid var(--border-color);
    background: transparent;
    font-family: 'Courier New', monospace;
}

.orb-icon {
    font-size: 0.9rem;
    font-weight: bold;
}

.orb-info {
    display: flex;
    flex-direction: column;
}

.orb-label {
    font-size: 0.7rem;
    color: var(--text-secondary);
    text-transform: uppercase;
}

.orb-value {
    font-weight: bold;
    color: var(--text-primary);
    font-size: 0.9rem;
}

.orb.bomb { border-left: 2px solid var(--text-primary); }
.orb.bomb .orb-value { color: var(--text-primary); }

.orb.point { border-left: 2px solid var(--text-primary); }
.orb.point .orb-value { color: var(--text-primary); }

.orb.health { border-left: 2px solid var(--text-primary); }
.orb.health .orb-value { color: var(--text-primary); }

.orb.multiplier { border-left: 2px solid var(--text-primary); }
.orb.multiplier .orb-value { color: var(--text-primary); }

.orb.special { border-left: 2px solid var(--text-primary); }
.orb.special .orb-value { color: var(--text-primary); }

.orb.chips { border-left: 2px solid var(--text-primary); }
.orb.chips .orb-value { color: var(--text-primary); }

.orb.moonrocks { border-left: 2px solid var(--text-primary); }
.orb.moonrocks .orb-value { color: var(--text-primary); }

/* Last Draw */
.last-draw {
    background: transparent;
    padding: 1rem;
    border: 1px solid var(--border-color);
    margin-bottom: 1.5rem;
    text-align: left;
    font-family: 'Courier New', monospace;
}

.last-draw h3 {
    margin-bottom: 0.75rem;
    color: var(--text-secondary);
    font-weight: bold;
    font-size: 0.9rem;
}

.last-draw .orb {
    display: flex;
    margin-bottom: 0.5rem;
}

.draw-result {
    font-size: 0.8rem;
    color: var(--text-secondary);
}

/* Action Buttons */
.action-buttons {
    text-align: center;
}

.draw-btn {
    width: 100%;
    max-width: 400px;
    padding: 1rem;
    font-size: 1rem;
}

/* Milestone Reached */
.milestone-reached {
    text-align: left;
    border: 1px solid var(--border-color);
    padding: 1.5rem;
    background: transparent;
    font-family: 'Courier New', monospace;
}

.milestone-reached h3 {
    color: var(--text-primary);
    font-size: 1rem;
    margin-bottom: 0.5rem;
    font-weight: bold;
}

.milestone-choices {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1rem;
    margin-top: 1.5rem;
}

.choice-card {
    background: transparent;
    padding: 1rem;
    border: 1px solid var(--border-color);
    font-family: 'Courier New', monospace;
}

.choice-card h4 {
    margin-bottom: 0.5rem;
    font-weight: bold;
    font-size: 0.9rem;
    color: var(--text-primary);
}

.choice-card p {
    color: var(--text-secondary);
    font-size: 0.8rem;
}

.choice-card .reward {
    font-weight: bold;
    margin: 0.75rem 0;
    color: var(--text-primary);
    font-size: 0.9rem;
}

.choice-card.cash-out .reward {
    color: var(--text-primary);
}

.choice-card.continue .reward {
    color: var(--text-primary);
}

.choice-card.disabled {
    opacity: 0.5;
}

.game-over-message {
    padding: 1.5rem;
    border: 1px solid var(--border-color);
    text-align: left;
    background: transparent;
    font-family: 'Courier New', monospace;
}

.game-over-message.death {
    background: transparent;
    border: 1px solid var(--text-primary);
}

.game-over-message.depleted {
    background: transparent;
    border: 1px solid var(--text-primary);
}

.game-over-message h3 {
    font-size: 1rem;
    margin-bottom: 0.5rem;
    font-weight: bold;
    color: var(--text-primary);
}

/* Shop View */
.shop-view {
    background: transparent;
    border: 1px solid var(--border-color);
    padding: 1.5rem;
    font-family: 'Courier New', monospace;
}

.shop-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 1rem;
    padding-bottom: 1rem;
    border-bottom: 1px solid var(--border-color);
}

.shop-header h2 {
    color: var(--text-primary);
    font-weight: bold;
    font-size: 1.1rem;
}

.chips-display {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    background: transparent;
    padding: 0.5rem 1rem;
    border: 1px solid var(--border-color);
    font-weight: bold;
    color: var(--text-primary);
    font-size: 0.9rem;
}

.shop-hint {
    color: var(--text-secondary);
    margin-bottom: 1.5rem;
    text-align: left;
    font-size: 0.9rem;
}

.shop-tier {
    margin-bottom: 1.5rem;
}

.tier-title {
    padding: 0.5rem 1rem;
    margin-bottom: 1rem;
    font-size: 0.8rem;
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--text-secondary);
    border-bottom: 1px solid var(--border-color);
    font-weight: bold;
}

.tier-common .tier-title {
    background: transparent;
    color: var(--text-secondary);
}

.tier-rare .tier-title {
    background: transparent;
    color: var(--text-secondary);
}

.tier-cosmic .tier-title {
    background: transparent;
    color: var(--text-secondary);
}

.shop-items {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 1rem;
}

.shop-item {
    background: transparent;
    padding: 1rem;
    border: 1px solid var(--border-color);
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    font-family: 'Courier New', monospace;
}

.shop-item.disabled {
    opacity: 0.4;
}

.item-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
}

.item-name {
    font-weight: bold;
    font-size: 0.8rem;
    color: var(--text-primary);
}

.item-price {
    color: var(--text-primary);
    font-weight: bold;
    font-size: 0.85rem;
}

.item-price::after {
    content: "";
    font-size: 0.75rem;
    opacity: 0.7;
}

.item-description {
    font-size: 0.75rem;
    color: var(--text-secondary);
    line-height: 1.3;
}

.item-bought {
    font-size: 0.75rem;
    color: var(--text-secondary);
}

.shop-footer {
    margin-top: 2rem;
    text-align: left;
    padding-top: 1rem;
    border-top: 1px solid var(--border-color);
}

.next-level-info {
    margin-bottom: 1rem;
}

.next-level-info p {
    color: var(--text-secondary);
    font-size: 0.9rem;
}

/* Round Complete/Lost Screens */
.round-complete-screen,
.round-lost-screen,
.between-rounds-screen {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    flex: 1;
    text-align: left;
}

.round-summary {
    background: transparent;
    padding: 2rem;
    border: 1px solid var(--border-color);
    margin: 1.5rem 0;
    max-width: 600px;
    width: 100%;
    font-family: 'Courier New', monospace;
}

.earnings {
    font-size: 1.2rem;
    color: var(--text-primary);
    font-weight: bold;
    margin: 0.5rem 0;
}

.net {
    font-size: 1rem;
    color: var(--text-primary);
}

.net.positive {
    color: var(--text-primary);
}

.net.negative {
    color: var(--text-primary);
}

.reason {
    color: var(--text-secondary);
}

/* Game Over Screen */
.game-over-screen {
    display: flex;
    flex-direction: column;
    align-items: center;
    flex: 1;
    padding: 2rem;
}

.game-over-screen h2 {
    font-size: 1.3rem;
    color: var(--text-primary);
    margin-bottom: 1.5rem;
    font-weight: bold;
}

.final-score {
    background: transparent;
    padding: 2rem 3rem;
    border: 1px solid var(--border-color);
    text-align: left;
    margin-bottom: 1rem;
    max-width: 600px;
    width: 100%;
    font-family: 'Courier New', monospace;
}

.score-label {
    display: block;
    color: var(--text-secondary);
    font-size: 0.8rem;
    text-transform: uppercase;
    margin-bottom: 0.5rem;
}

.score-value {
    display: block;
    font-size: 2rem;
    font-weight: bold;
    color: var(--text-primary);
}

.score-unit {
    display: block;
    color: var(--text-secondary);
    font-size: 0.9rem;
}

.eligible-notice {
    color: var(--text-primary);
    margin-bottom: 1.5rem;
    font-size: 0.9rem;
}

.ineligible-notice {
    color: var(--text-primary);
    margin-bottom: 1.5rem;
    font-size: 0.9rem;
}

.game-stats {
    background: transparent;
    padding: 1.5rem;
    border: 1px solid var(--border-color);
    width: 100%;
    max-width: 600px;
    margin-bottom: 1.5rem;
    font-family: 'Courier New', monospace;
}

.game-stats h3 {
    margin-bottom: 1rem;
    color: var(--text-primary);
    font-weight: bold;
    font-size: 0.95rem;
}

.stats-list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
}

.stat-row {
    display: flex;
    justify-content: space-between;
    padding: 0.5rem;
    background: transparent;
    border: 1px solid var(--border-color);
    font-family: 'Courier New', monospace;
    font-size: 0.9rem;
}

.stat-row span:first-child {
    color: var(--text-secondary);
}

/* Message Log */
.message-log {
    position: fixed;
    bottom: 1rem;
    right: 1rem;
    max-width: 350px;
}

.message {
    background: var(--bg-secondary);
    padding: 0.75rem 1rem;
    border: 1px solid var(--border-color);
    margin-top: 0.5rem;
    font-size: 0.8rem;
    border-left: 2px solid var(--text-primary);
    font-family: 'Courier New', monospace;
    color: var(--text-primary);
}

/* Error messages */
.error {
    color: var(--text-primary);
    background: transparent;
    padding: 1rem;
    border: 1px solid var(--text-primary);
    text-align: left;
    font-family: 'Courier New', monospace;
    font-size: 0.9rem;
}

/* Round Start Screen */
.round-start-screen {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    flex: 1;
    text-align: left;
}

.round-start-screen h2 {
    color: var(--text-primary);
    margin-bottom: 1rem;
    font-weight: bold;
    font-size: 1.1rem;
}

.round-start-screen p {
    color: var(--text-secondary);
    margin-bottom: 1.5rem;
    font-size: 0.9rem;
}

/* Responsive */
@media (max-width: 600px) {
    .stats-grid {
        grid-template-columns: 1fr;
    }
    
    .milestone-choices {
        grid-template-columns: 1fr;
    }
    
    .shop-items {
        grid-template-columns: 1fr;
    }
    
    .game-header {
        flex-direction: column;
        gap: 0.5rem;
    }
    
    .game-container {
        max-width: 100%;
    }
}
"#;
