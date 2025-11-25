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
                h1 { class: "game-title", "GLITCH BOMB" }
            }
            div { class: "header-center",
                if round > 0 {
                    span { class: "round-indicator", "Round {round}/5" }
                }
            }
            div { class: "header-right",
                div { class: "moon-rocks",
                    span { class: "moon-rocks-icon", "" }
                    span { class: "moon-rocks-value", "{moon_rocks}" }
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
                h2 { "Welcome to GLITCH BOMB" }
                p { class: "game-description",
                    "A roguelike orb-drawing game where you balance risk and reward."
                }
                div { class: "rules-summary",
                    h3 { "How to Play:" }
                    ul {
                        li { "Draw orbs from the bag to earn points" }
                        li { "Reach the milestone to cash out or continue" }
                        li { "Watch out for bombs - they deal damage!" }
                        li { "Complete 5 rounds to finish the game" }
                        li { "Your final Moon Rocks = Your score" }
                    }
                }
                div { class: "starting-info",
                    p { "Starting Moon Rocks: 1,000" }
                }
                button {
                    class: "btn btn-primary btn-large",
                    onclick: move |_| on_start.call(()),
                    "Start Game"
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
            h2 { "Ready to Start?" }
            p { "Entry cost for Level 1: {entry_cost} Moon Rocks" }
            if can_afford {
                button {
                    class: "btn btn-primary",
                    onclick: move |_| on_start.call(()),
                    "Pay & Start Round"
                }
            } else {
                p { class: "error", "Not enough Moon Rocks!" }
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
                h2 { "Level {level_num}" }
                div { class: "level-stats-row",
                    div { class: "stat",
                        span { class: "stat-label", "Chips" }
                        span { class: "stat-value chips", "{round_chips}" }
                    }
                }
            }

            // Main stats grid
            div { class: "stats-grid",
                div { class: "stat-card points",
                    div { class: "stat-value", "{points}" }
                    div { class: "stat-label", "Points" }
                    div { class: "progress-bar",
                        div { 
                            class: "progress-fill",
                            style: "width: {progress_pct}%",
                        }
                    }
                    div { class: "stat-sublabel", "Goal: {milestone}" }
                }
                div { class: "stat-card health",
                    div { class: "stat-value", "{health}" }
                    div { class: "stat-label", "Health" }
                    HealthBar { current: health, max: 5 }
                }
                div { class: "stat-card multiplier",
                    div { class: "stat-value", "{multiplier:.1}x" }
                    div { class: "stat-label", "Multiplier" }
                }
                div { class: "stat-card orbs",
                    div { class: "stat-value", "{orbs_remaining}" }
                    div { class: "stat-label", "Orbs Left" }
                }
            }

            // Last drawn orb display
            if let Some(draw) = last_draw {
                div { class: "last-draw",
                    h3 { "Last Draw:" }
                    OrbDisplay { orb: draw.orb.orb }
                    div { class: "draw-result",
                        span { "Points: {draw.points_after.value()}" }
                        span { " | Health: {draw.health_after.value()}" }
                        span { " | Mult: {draw.multiplier_after.value():.1}x" }
                    }
                }
            }

            // Action buttons
            div { class: "action-buttons",
                if is_dead {
                    div { class: "game-over-message death",
                        h3 { "YOU DIED!" }
                        p { "Your health reached 0. Round lost!" }
                    }
                } else if is_depleted {
                    div { class: "game-over-message depleted",
                        h3 { "BAG DEPLETED!" }
                        p { "Ran out of orbs before reaching milestone. Round lost!" }
                    }
                } else if at_milestone {
                    div { class: "milestone-reached",
                        h3 { "MILESTONE REACHED!" }
                        p { "You earned {points} points!" }
                        div { class: "milestone-choices",
                            div { class: "choice-card cash-out",
                                h4 { "Cash Out" }
                                p { "Convert points to Moon Rocks" }
                                p { class: "reward", "+{points} Moon Rocks" }
                                button {
                                    class: "btn btn-success",
                                    onclick: move |_| on_cash_out.call(()),
                                    "Cash Out"
                                }
                            }
                            if !is_final_level {
                                div { class: "choice-card continue",
                                    h4 { "Continue" }
                                    p { "Convert points to Glitch Chips" }
                                    p { class: "reward", "+{points} Chips" }
                                    button {
                                        class: "btn btn-primary",
                                        onclick: move |_| on_continue.call(()),
                                        "Continue to Level {level_num + 1}"
                                    }
                                }
                            } else {
                                div { class: "choice-card continue disabled",
                                    h4 { "Final Level!" }
                                    p { "This is level 7 - you must cash out" }
                                }
                            }
                        }
                    }
                } else if can_draw {
                    button {
                        class: "btn btn-primary btn-large draw-btn",
                        onclick: move |_| on_draw.call(()),
                        "Draw Orb"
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
    let (class_name, icon, label, value) = match orb {
        Orb::Bomb(dmg) => ("orb bomb", "", "BOMB", format!("-{} HP", dmg)),
        Orb::Point(pts) => ("orb point", "", "POINTS", format!("+{}", pts)),
        Orb::Health(heal) => ("orb health", "", "HEALTH", format!("+{}", heal)),
        Orb::Multiplier(mult) => ("orb multiplier", "", "MULT", format!("+{:.1}x", mult)),
        Orb::PointsPerAnyOrb(val) => ("orb special", "", "PTS/ORB", format!("{}x orbs", val)),
        Orb::PointsPerBombPulled(val) => ("orb special", "", "PTS/BOMB", format!("{}x bombs", val)),
        Orb::GlitchChips(chips) => ("orb chips", "", "CHIPS", format!("+{}", chips)),
        Orb::MoonRocks(rocks) => ("orb moonrocks", "", "MR", format!("+{}", rocks)),
    };

    rsx! {
        div { class: "{class_name}",
            span { class: "orb-icon", "{icon}" }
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
                        span { class: "chip-icon", "" }
                        span { "{available_chips}" }
                    }
                }
            }

            p { class: "shop-hint", "Purchase orbs to add to your bag for future levels" }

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
                    p { "Next Level: {next_level}" }
                    p { "Entry Cost: {next_level_cost} Moon Rocks" }
                }
                if can_afford_next_level {
                    button {
                        class: "btn btn-primary",
                        onclick: move |_| on_exit.call(()),
                        "Exit Shop & Start Level {next_level}"
                    }
                } else {
                    div { class: "error",
                        p { "Cannot afford next level entry!" }
                        p { "Need {next_level_cost} Moon Rocks, have {moon_rocks}" }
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
            h2 { "Round Complete!" }
            div { class: "round-summary",
                p { "Cashed out at Level {level}" }
                p { class: "earnings", "+{moon_rocks_earned} Moon Rocks" }
                p { class: if net >= 0 { "net positive" } else { "net negative" },
                    "Net: {net:+}"
                }
            }
            if !is_final_round {
                button {
                    class: "btn btn-primary",
                    onclick: move |_| on_next.call(()),
                    "Start Next Round"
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
            h2 { "Round Lost!" }
            div { class: "round-summary",
                p { "Lost at Level {level}" }
                p { class: "reason", "Reason: {reason}" }
                p { class: "net negative", "Net: {net}" }
            }
            if !is_final_round {
                button {
                    class: "btn btn-primary",
                    onclick: move |_| on_next.call(()),
                    "Start Next Round"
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
            h2 { "Round {completed_round} Complete!" }
            p { "Current Moon Rocks: {moon_rocks}" }
            p { "Ready for Round {next_round}?" }
            button {
                class: "btn btn-primary",
                onclick: move |_| on_start.call(()),
                "Start Round {next_round}"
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
            h2 { if is_eligible { "GAME COMPLETE!" } else { "GAME OVER" } }
            
            div { class: "final-score",
                span { class: "score-label", "Final Score" }
                span { class: "score-value", "{final_score}" }
                span { class: "score-unit", "Moon Rocks" }
            }

            if is_eligible {
                p { class: "eligible-notice", "Eligible for Leaderboard!" }
            } else {
                p { class: "ineligible-notice", "Not eligible for leaderboard (bankrupt)" }
            }

            div { class: "game-stats",
                h3 { "Statistics" }
                div { class: "stats-list",
                    div { class: "stat-row",
                        span { "Rounds Completed:" }
                        span { "{stats.rounds_completed}" }
                    }
                    div { class: "stat-row",
                        span { "Total Levels:" }
                        span { "{stats.total_levels_completed}" }
                    }
                    div { class: "stat-row",
                        span { "Total Points:" }
                        span { "{stats.total_points_earned}" }
                    }
                    div { class: "stat-row",
                        span { "Orbs Drawn:" }
                        span { "{stats.total_orbs_drawn}" }
                    }
                    div { class: "stat-row",
                        span { "Shop Purchases:" }
                        span { "{stats.total_shop_purchases}" }
                    }
                    div { class: "stat-row",
                        span { "Best Round Net:" }
                        span { "{stats.best_round_net:+}" }
                    }
                    div { class: "stat-row",
                        span { "Best Level Points:" }
                        span { "{stats.best_level_points}" }
                    }
                }
            }

            button {
                class: "btn btn-primary btn-large",
                onclick: move |_| on_restart.call(()),
                "Play Again"
            }
        }
    }
}

// =============================================================================
// CSS STYLES
// =============================================================================

const GAME_STYLES: &str = r#"
:root {
    --bg-primary: #1a1a2e;
    --bg-secondary: #16213e;
    --bg-card: #0f3460;
    --accent-primary: #e94560;
    --accent-secondary: #533483;
    --text-primary: #eee;
    --text-secondary: #aaa;
    --success: #00d26a;
    --warning: #ffc107;
    --danger: #dc3545;
    --chips-color: #9d4edd;
    --moonrocks-color: #f9c74f;
    --health-color: #00d26a;
    --bomb-color: #dc3545;
    --point-color: #4cc9f0;
    --mult-color: #f72585;
}

* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}

body {
    font-family: 'Segoe UI', system-ui, sans-serif;
    background: var(--bg-primary);
    color: var(--text-primary);
    min-height: 100vh;
}

.game-container {
    max-width: 800px;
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
    border-radius: 8px;
    margin-bottom: 1rem;
}

.game-title {
    font-size: 1.5rem;
    color: var(--accent-primary);
    letter-spacing: 2px;
}

.round-indicator {
    background: var(--accent-secondary);
    padding: 0.5rem 1rem;
    border-radius: 20px;
    font-weight: bold;
}

.moon-rocks {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    background: var(--bg-card);
    padding: 0.5rem 1rem;
    border-radius: 8px;
}

.moon-rocks-icon {
    font-size: 1.2rem;
}

.moon-rocks-value {
    font-size: 1.2rem;
    font-weight: bold;
    color: var(--moonrocks-color);
}

/* Game Content */
.game-content {
    flex: 1;
    display: flex;
    flex-direction: column;
}

/* Buttons */
.btn {
    padding: 0.75rem 1.5rem;
    border: none;
    border-radius: 8px;
    cursor: pointer;
    font-size: 1rem;
    font-weight: bold;
    transition: all 0.2s;
}

.btn:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(0,0,0,0.3);
}

.btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
}

.btn-primary {
    background: var(--accent-primary);
    color: white;
}

.btn-success {
    background: var(--success);
    color: white;
}

.btn-small {
    padding: 0.5rem 1rem;
    font-size: 0.875rem;
}

.btn-large {
    padding: 1rem 2rem;
    font-size: 1.25rem;
}

/* Start Screen */
.start-screen {
    display: flex;
    justify-content: center;
    align-items: center;
    flex: 1;
}

.start-content {
    text-align: center;
    background: var(--bg-secondary);
    padding: 2rem;
    border-radius: 16px;
    max-width: 500px;
}

.start-content h2 {
    color: var(--accent-primary);
    margin-bottom: 1rem;
}

.game-description {
    color: var(--text-secondary);
    margin-bottom: 1.5rem;
}

.rules-summary {
    text-align: left;
    background: var(--bg-card);
    padding: 1rem;
    border-radius: 8px;
    margin-bottom: 1.5rem;
}

.rules-summary h3 {
    margin-bottom: 0.5rem;
    color: var(--accent-secondary);
}

.rules-summary ul {
    list-style: none;
    padding-left: 1rem;
}

.rules-summary li {
    padding: 0.25rem 0;
    color: var(--text-secondary);
}

.rules-summary li::before {
    content: ">";
    color: var(--accent-primary);
    margin-right: 0.5rem;
}

.starting-info {
    margin-bottom: 1.5rem;
    color: var(--moonrocks-color);
    font-weight: bold;
}

/* Level View */
.level-view {
    background: var(--bg-secondary);
    border-radius: 16px;
    padding: 1.5rem;
}

.level-header {
    text-align: center;
    margin-bottom: 1.5rem;
}

.level-header h2 {
    color: var(--accent-primary);
    font-size: 1.5rem;
}

.level-stats-row {
    display: flex;
    justify-content: center;
    gap: 2rem;
    margin-top: 0.5rem;
}

.stat {
    display: flex;
    align-items: center;
    gap: 0.5rem;
}

.stat-label {
    color: var(--text-secondary);
}

.stat-value.chips {
    color: var(--chips-color);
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
    background: var(--bg-card);
    padding: 1rem;
    border-radius: 12px;
    text-align: center;
}

.stat-card .stat-value {
    font-size: 2rem;
    font-weight: bold;
}

.stat-card .stat-label {
    color: var(--text-secondary);
    font-size: 0.875rem;
    text-transform: uppercase;
}

.stat-card .stat-sublabel {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-top: 0.25rem;
}

.stat-card.points .stat-value { color: var(--point-color); }
.stat-card.health .stat-value { color: var(--health-color); }
.stat-card.multiplier .stat-value { color: var(--mult-color); }
.stat-card.orbs .stat-value { color: var(--text-primary); }

/* Progress Bar */
.progress-bar {
    height: 8px;
    background: var(--bg-primary);
    border-radius: 4px;
    margin-top: 0.5rem;
    overflow: hidden;
}

.progress-fill {
    height: 100%;
    background: linear-gradient(90deg, var(--point-color), var(--success));
    border-radius: 4px;
    transition: width 0.3s ease;
}

/* Health Bar */
.health-bar {
    display: flex;
    justify-content: center;
    gap: 4px;
    margin-top: 0.5rem;
}

.health-pip {
    width: 24px;
    height: 24px;
    border-radius: 4px;
    border: 2px solid var(--health-color);
}

.health-pip.filled {
    background: var(--health-color);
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
    border-radius: 8px;
    background: var(--bg-card);
}

.orb-icon {
    font-size: 1.5rem;
}

.orb-info {
    display: flex;
    flex-direction: column;
}

.orb-label {
    font-size: 0.75rem;
    color: var(--text-secondary);
    text-transform: uppercase;
}

.orb-value {
    font-weight: bold;
}

.orb.bomb { border-left: 4px solid var(--bomb-color); }
.orb.bomb .orb-value { color: var(--bomb-color); }

.orb.point { border-left: 4px solid var(--point-color); }
.orb.point .orb-value { color: var(--point-color); }

.orb.health { border-left: 4px solid var(--health-color); }
.orb.health .orb-value { color: var(--health-color); }

.orb.multiplier { border-left: 4px solid var(--mult-color); }
.orb.multiplier .orb-value { color: var(--mult-color); }

.orb.special { border-left: 4px solid var(--warning); }
.orb.special .orb-value { color: var(--warning); }

.orb.chips { border-left: 4px solid var(--chips-color); }
.orb.chips .orb-value { color: var(--chips-color); }

.orb.moonrocks { border-left: 4px solid var(--moonrocks-color); }
.orb.moonrocks .orb-value { color: var(--moonrocks-color); }

/* Last Draw */
.last-draw {
    background: var(--bg-card);
    padding: 1rem;
    border-radius: 12px;
    margin-bottom: 1.5rem;
    text-align: center;
}

.last-draw h3 {
    margin-bottom: 0.75rem;
    color: var(--text-secondary);
}

.last-draw .orb {
    display: inline-flex;
    margin-bottom: 0.5rem;
}

.draw-result {
    font-size: 0.875rem;
    color: var(--text-secondary);
}

/* Action Buttons */
.action-buttons {
    text-align: center;
}

.draw-btn {
    width: 100%;
    max-width: 300px;
    padding: 1.5rem;
    font-size: 1.5rem;
}

/* Milestone Reached */
.milestone-reached {
    text-align: center;
}

.milestone-reached h3 {
    color: var(--success);
    font-size: 1.5rem;
    margin-bottom: 0.5rem;
}

.milestone-choices {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1rem;
    margin-top: 1.5rem;
}

.choice-card {
    background: var(--bg-card);
    padding: 1.5rem;
    border-radius: 12px;
}

.choice-card h4 {
    margin-bottom: 0.5rem;
}

.choice-card p {
    color: var(--text-secondary);
    font-size: 0.875rem;
}

.choice-card .reward {
    font-weight: bold;
    margin: 0.75rem 0;
}

.choice-card.cash-out .reward {
    color: var(--moonrocks-color);
}

.choice-card.continue .reward {
    color: var(--chips-color);
}

.choice-card.disabled {
    opacity: 0.6;
}

.game-over-message {
    padding: 2rem;
    border-radius: 12px;
    text-align: center;
}

.game-over-message.death {
    background: rgba(220, 53, 69, 0.2);
    border: 2px solid var(--danger);
}

.game-over-message.depleted {
    background: rgba(255, 193, 7, 0.2);
    border: 2px solid var(--warning);
}

.game-over-message h3 {
    font-size: 1.5rem;
    margin-bottom: 0.5rem;
}

/* Shop View */
.shop-view {
    background: var(--bg-secondary);
    border-radius: 16px;
    padding: 1.5rem;
}

.shop-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 1rem;
}

.shop-header h2 {
    color: var(--chips-color);
}

.chips-display {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    background: var(--bg-card);
    padding: 0.5rem 1rem;
    border-radius: 8px;
    font-weight: bold;
    color: var(--chips-color);
}

.shop-hint {
    color: var(--text-secondary);
    margin-bottom: 1.5rem;
    text-align: center;
}

.shop-tier {
    margin-bottom: 1.5rem;
}

.tier-title {
    padding: 0.5rem 1rem;
    border-radius: 8px;
    margin-bottom: 1rem;
    font-size: 0.875rem;
    text-transform: uppercase;
    letter-spacing: 1px;
}

.tier-common .tier-title {
    background: rgba(170, 170, 170, 0.2);
    color: #aaa;
}

.tier-rare .tier-title {
    background: rgba(157, 78, 221, 0.2);
    color: var(--chips-color);
}

.tier-cosmic .tier-title {
    background: rgba(249, 199, 79, 0.2);
    color: var(--moonrocks-color);
}

.shop-items {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: 1rem;
}

.shop-item {
    background: var(--bg-card);
    padding: 1rem;
    border-radius: 8px;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
}

.shop-item.disabled {
    opacity: 0.5;
}

.item-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
}

.item-name {
    font-weight: bold;
    font-size: 0.875rem;
}

.item-price {
    color: var(--chips-color);
    font-weight: bold;
}

.item-price::after {
    content: " chips";
    font-size: 0.75rem;
    opacity: 0.7;
}

.item-description {
    font-size: 0.75rem;
    color: var(--text-secondary);
}

.item-bought {
    font-size: 0.75rem;
    color: var(--accent-secondary);
}

.shop-footer {
    margin-top: 2rem;
    text-align: center;
    padding-top: 1rem;
    border-top: 1px solid var(--bg-card);
}

.next-level-info {
    margin-bottom: 1rem;
}

.next-level-info p {
    color: var(--text-secondary);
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
    text-align: center;
}

.round-summary {
    background: var(--bg-secondary);
    padding: 2rem;
    border-radius: 16px;
    margin: 1.5rem 0;
}

.earnings {
    font-size: 1.5rem;
    color: var(--moonrocks-color);
    font-weight: bold;
    margin: 0.5rem 0;
}

.net {
    font-size: 1.25rem;
}

.net.positive {
    color: var(--success);
}

.net.negative {
    color: var(--danger);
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
    font-size: 2rem;
    color: var(--accent-primary);
    margin-bottom: 1.5rem;
}

.final-score {
    background: var(--bg-secondary);
    padding: 2rem 3rem;
    border-radius: 16px;
    text-align: center;
    margin-bottom: 1rem;
}

.score-label {
    display: block;
    color: var(--text-secondary);
    font-size: 0.875rem;
    text-transform: uppercase;
    margin-bottom: 0.5rem;
}

.score-value {
    display: block;
    font-size: 3rem;
    font-weight: bold;
    color: var(--moonrocks-color);
}

.score-unit {
    display: block;
    color: var(--text-secondary);
}

.eligible-notice {
    color: var(--success);
    margin-bottom: 1.5rem;
}

.ineligible-notice {
    color: var(--danger);
    margin-bottom: 1.5rem;
}

.game-stats {
    background: var(--bg-secondary);
    padding: 1.5rem;
    border-radius: 16px;
    width: 100%;
    max-width: 400px;
    margin-bottom: 1.5rem;
}

.game-stats h3 {
    margin-bottom: 1rem;
    color: var(--text-secondary);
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
    background: var(--bg-card);
    border-radius: 4px;
}

.stat-row span:first-child {
    color: var(--text-secondary);
}

/* Message Log */
.message-log {
    position: fixed;
    bottom: 1rem;
    right: 1rem;
    max-width: 300px;
}

.message {
    background: var(--bg-secondary);
    padding: 0.75rem 1rem;
    border-radius: 8px;
    margin-top: 0.5rem;
    font-size: 0.875rem;
    border-left: 4px solid var(--accent-primary);
}

/* Error messages */
.error {
    color: var(--danger);
    background: rgba(220, 53, 69, 0.1);
    padding: 1rem;
    border-radius: 8px;
    text-align: center;
}

/* Round Start Screen */
.round-start-screen {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    flex: 1;
    text-align: center;
}

.round-start-screen h2 {
    color: var(--accent-primary);
    margin-bottom: 1rem;
}

.round-start-screen p {
    color: var(--text-secondary);
    margin-bottom: 1.5rem;
}

/* Responsive */
@media (max-width: 600px) {
    .stats-grid {
        grid-template-columns: repeat(2, 1fr);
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
}
"#;
