//! Terminal UI for Glitch Bomb using ratatui.
//!
//! Provides a simple black/white data view to play the game from start to finish.

use std::io;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame, Terminal,
};

use crate::{
    game::{get_full_summary, GameEffect, GamePhase, GameState},
    level::LevelPhase,
    round::RoundPhase,
    shop::{ShopCatalog, ShopTier},
    GameController,
};

// =============================================================================
// APP STATE
// =============================================================================

/// Main application state for the TUI
pub struct App {
    /// The game controller
    controller: GameController,
    /// Current message to display
    message: String,
    /// Whether to quit the app
    should_quit: bool,
    /// Shop selection state
    shop_selection: ListState,
    /// Last drawn orb info for display
    last_draw_info: Option<String>,
    /// Effect log for recent actions
    effect_log: Vec<String>,
}

impl App {
    /// Create a new app instance
    pub fn new() -> Self {
        Self {
            controller: GameController::new(),
            message: "Welcome to Glitch Bomb! Press [Enter] to start.".to_string(),
            should_quit: false,
            shop_selection: ListState::default(),
            last_draw_info: None,
            effect_log: Vec::new(),
        }
    }

    /// Log an effect message
    fn log_effect(&mut self, msg: String) {
        self.effect_log.push(msg);
        // Keep only last 10 messages
        if self.effect_log.len() > 10 {
            self.effect_log.remove(0);
        }
    }

    /// Process effects and update messages
    fn process_effects(&mut self, effects: Vec<GameEffect>) {
        for effect in effects {
            match effect {
                GameEffect::GameStarted { .. } => {
                    self.log_effect("Game started!".to_string());
                }
                GameEffect::RoundStarted { round } => {
                    self.log_effect(format!("Round {} started!", round.value()));
                }
                GameEffect::RoundCompleted { round, outcome, new_moon_rocks } => {
                    self.log_effect(format!(
                        "Round {} completed! Net: {} | Total: {} MR",
                        round.value(),
                        outcome.net_moon_rocks(),
                        new_moon_rocks.value()
                    ));
                }
                GameEffect::GameCompleted { final_score, is_leaderboard_eligible } => {
                    self.message = format!(
                        "GAME OVER! Final Score: {} Moon Rocks{}",
                        final_score.value(),
                        if is_leaderboard_eligible { " (Leaderboard Eligible!)" } else { "" }
                    );
                }
                GameEffect::PlayerBankrupt { round } => {
                    self.message = format!("BANKRUPT at Round {}!", round.value());
                }
                GameEffect::MoonRocksChanged { old_value, new_value, delta } => {
                    if delta != 0 {
                        let sign = if delta > 0 { "+" } else { "" };
                        self.log_effect(format!("Moon Rocks: {} ({}{} = {})", old_value.value(), sign, delta, new_value.value()));
                    }
                }
                GameEffect::RoundEffect(re) => {
                    use crate::round::RoundEffect;
                    match re {
                        RoundEffect::LevelStarted { level, cost } => {
                            self.log_effect(format!("Level {} started (cost: {} MR)", level.value(), cost));
                        }
                        RoundEffect::LevelCompleted { level, points } => {
                            self.log_effect(format!("Level {} complete! {} pts", level.value(), points));
                        }
                        RoundEffect::ShopEntered { chips_available } => {
                            self.message = format!("Shop opened! {} Glitch Chips available", chips_available.value());
                            self.shop_selection.select(Some(0));
                        }
                        RoundEffect::ItemPurchased { item_id: _, cost, orb } => {
                            self.log_effect(format!("Purchased {} for {} chips", orb.type_name(), cost));
                        }
                        RoundEffect::ShopExited { .. } => {
                            self.message = "Left shop".to_string();
                        }
                        RoundEffect::CashedOut { level, moon_rocks } => {
                            self.log_effect(format!("CASHED OUT at Level {} for {} MR!", level.value(), moon_rocks.value()));
                        }
                        RoundEffect::RoundLost { level, reason } => {
                            let reason_str = match reason {
                                crate::round::RoundLossReason::Death { fatal_damage } => {
                                    format!("DIED! ({} damage)", fatal_damage)
                                }
                                crate::round::RoundLossReason::BagDepleted { points_short } => {
                                    format!("Bag depleted! {} points short", points_short)
                                }
                            };
                            self.message = format!("Round lost at Level {}: {}", level.value(), reason_str);
                        }
                        RoundEffect::LevelEffect(le) => {
                            use crate::level::LevelEffect;
                            match le {
                                LevelEffect::OrbDrawn(orb) => {
                                    self.last_draw_info = Some(format!("Drew: {}", orb.orb.type_name()));
                                }
                                LevelEffect::PointsEarned(pts) => {
                                    self.log_effect(format!("+{} points", pts));
                                }
                                LevelEffect::DamageTaken(dmg) => {
                                    self.log_effect(format!("-{} health!", dmg));
                                }
                                LevelEffect::HealthRestored(hp) => {
                                    self.log_effect(format!("+{} health", hp));
                                }
                                LevelEffect::MultiplierIncreased(m) => {
                                    self.log_effect(format!("+{:.1}x multiplier", m));
                                }
                                LevelEffect::ChipsEarned(c) => {
                                    self.log_effect(format!("+{} chips", c));
                                }
                                LevelEffect::MoonRocksEarned(mr) => {
                                    self.log_effect(format!("+{} Moon Rocks", mr));
                                }
                                LevelEffect::MilestoneReached { points, milestone } => {
                                    self.message = format!(
                                        "MILESTONE REACHED! {} / {} pts - [C]ash out or [N]ext level?",
                                        points, milestone
                                    );
                                }
                                LevelEffect::PlayerDied { damage } => {
                                    self.log_effect(format!("FATAL! {} damage killed you!", damage));
                                }
                                LevelEffect::BagDepleted { points, needed } => {
                                    self.log_effect(format!("Bag empty! {} / {} pts", points, needed));
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    /// Handle a key press
    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
            }
            _ => {
                self.handle_game_input(key);
            }
        }
    }

    /// Handle game-specific input
    fn handle_game_input(&mut self, key: KeyCode) {
        let state = self.controller.state();
        
        match &state.phase {
            GamePhase::Ready => {
                if matches!(key, KeyCode::Enter | KeyCode::Char(' ')) {
                    match self.controller.start_game() {
                        Ok(effects) => {
                            // After starting, we need to also start the round
                            self.process_effects(effects);
                            self.message = "Game started! Press [Enter] to start Round 1.".to_string();
                        }
                        Err(e) => {
                            self.message = format!("Error: {:?}", e);
                        }
                    }
                }
            }
            GamePhase::RoundInProgress(round_state) => {
                match &round_state.round_state.phase {
                    RoundPhase::AwaitingStart(_) => {
                        if matches!(key, KeyCode::Enter | KeyCode::Char(' ')) {
                            match self.controller.start_round() {
                                Ok(effects) => {
                                    self.process_effects(effects);
                                    self.message = "Round started! Draw orbs to earn points.".to_string();
                                }
                                Err(e) => {
                                    self.message = format!("Error: {:?}", e);
                                }
                            }
                        }
                    }
                    RoundPhase::PlayingLevel(playing_state) => {
                        match &playing_state.level_state.phase {
                            LevelPhase::Drawing(_) => {
                                if matches!(key, KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('d')) {
                                    match self.controller.draw_orb() {
                                        Ok(effects) => {
                                            self.process_effects(effects);
                                        }
                                        Err(e) => {
                                            self.message = format!("Error: {:?}", e);
                                        }
                                    }
                                }
                            }
                            LevelPhase::MilestoneReached(_) => {
                                match key {
                                    KeyCode::Char('c') | KeyCode::Char('C') => {
                                        match self.controller.cash_out() {
                                            Ok(effects) => {
                                                self.process_effects(effects);
                                            }
                                            Err(e) => {
                                                self.message = format!("Error: {:?}", e);
                                            }
                                        }
                                    }
                                    KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Enter => {
                                        match self.controller.continue_level() {
                                            Ok(effects) => {
                                                self.process_effects(effects);
                                            }
                                            Err(e) => {
                                                self.message = format!("Error: {:?}", e);
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                    RoundPhase::Shopping(_) => {
                        self.handle_shop_input(key);
                    }
                    _ => {}
                }
            }
            GamePhase::BetweenRounds(_) => {
                if matches!(key, KeyCode::Enter | KeyCode::Char(' ')) {
                    match self.controller.start_next_round() {
                        Ok(effects) => {
                            self.process_effects(effects);
                        }
                        Err(e) => {
                            self.message = format!("Error: {:?}", e);
                        }
                    }
                }
            }
            GamePhase::GameOver(_) | GamePhase::Bankrupt(_) => {
                if matches!(key, KeyCode::Enter | KeyCode::Char(' ')) {
                    // Start a new game
                    self.controller = GameController::new();
                    self.message = "New game! Press [Enter] to start.".to_string();
                    self.effect_log.clear();
                    self.last_draw_info = None;
                }
            }
        }
    }

    /// Handle shop input
    fn handle_shop_input(&mut self, key: KeyCode) {
        let items = ShopCatalog::all_items();
        let items_len = items.len();
        
        match key {
            KeyCode::Up | KeyCode::Char('k') => {
                let i = self.shop_selection.selected().unwrap_or(0);
                if i > 0 {
                    self.shop_selection.select(Some(i - 1));
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let i = self.shop_selection.selected().unwrap_or(0);
                if i < items_len.saturating_sub(1) {
                    self.shop_selection.select(Some(i + 1));
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(i) = self.shop_selection.selected() {
                    if i < items_len {
                        let item_id = items[i].id;
                        match self.controller.purchase_item(item_id) {
                            Ok(effects) => {
                                self.process_effects(effects);
                            }
                            Err(e) => {
                                self.message = format!("Cannot purchase: {:?}", e);
                            }
                        }
                    }
                }
            }
            KeyCode::Char('e') | KeyCode::Char('E') => {
                match self.controller.exit_shop() {
                    Ok(effects) => {
                        self.process_effects(effects);
                    }
                    Err(e) => {
                        self.message = format!("Cannot exit shop: {:?}", e);
                    }
                }
            }
            _ => {}
        }
    }
}

// =============================================================================
// UI RENDERING
// =============================================================================

/// Draw the UI
pub fn draw(f: &mut Frame, app: &mut App) {
    let state = app.controller.state();

    // Main layout: header, content, footer
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(10),     // Content
            Constraint::Length(5),  // Effect log
            Constraint::Length(3),  // Footer/controls
        ])
        .split(f.area());

    // Header
    draw_header(f, chunks[0], state);

    // Content (depends on game phase)
    draw_content(f, chunks[1], app);

    // Effect log
    draw_effect_log(f, chunks[2], app);

    // Footer
    draw_footer(f, chunks[3], app);
}

fn draw_header(f: &mut Frame, area: Rect, state: &GameState) {
    let summary = get_full_summary(state);
    
    let header_text = format!(
        "GLITCH BOMB | Round {}/5 | Moon Rocks: {} | Phase: {}",
        summary.round_summary.as_ref().map(|r| r.round_number).unwrap_or(0),
        summary.game_summary.moon_rocks,
        summary.game_summary.phase_name
    );

    let header = Paragraph::new(header_text)
        .style(Style::default().add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL).title(" Status "));

    f.render_widget(header, area);
}

fn draw_content(f: &mut Frame, area: Rect, app: &mut App) {
    // Clone the state to avoid borrow conflicts
    let state = app.controller.state().clone();
    
    match &state.phase {
        GamePhase::Ready => {
            draw_welcome_screen(f, area);
        }
        GamePhase::RoundInProgress(round_state) => {
            match &round_state.round_state.phase {
                RoundPhase::AwaitingStart(_) => {
                    draw_round_start_screen(f, area, &state);
                }
                RoundPhase::PlayingLevel(_) => {
                    draw_level_screen(f, area, &state, app);
                }
                RoundPhase::Shopping(_) => {
                    draw_shop_screen(f, area, &state, app);
                }
                _ => {
                    draw_round_end_screen(f, area, &state);
                }
            }
        }
        GamePhase::BetweenRounds(between) => {
            draw_between_rounds_screen(f, area, &state, between);
        }
        GamePhase::GameOver(game_over) => {
            draw_game_over_screen(f, area, game_over);
        }
        GamePhase::Bankrupt(bankrupt) => {
            draw_bankrupt_screen(f, area, bankrupt);
        }
    }
}

fn draw_welcome_screen(f: &mut Frame, area: Rect) {
    let text = vec![
        Line::from(""),
        Line::from(Span::styled("Welcome to GLITCH BOMB!", Style::default().add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from("A roguelike score-based game."),
        Line::from(""),
        Line::from("GOAL: Maximize your Moon Rocks over 5 rounds."),
        Line::from(""),
        Line::from("Each round: Draw orbs, reach milestones, cash out or continue."),
        Line::from(""),
        Line::from("Starting Moon Rocks: 1,000"),
        Line::from(""),
        Line::from(Span::styled("[Enter] Start Game", Style::default().add_modifier(Modifier::BOLD))),
    ];
    
    let para = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Glitch Bomb "))
        .wrap(Wrap { trim: true });
    
    f.render_widget(para, area);
}

fn draw_round_start_screen(f: &mut Frame, area: Rect, state: &GameState) {
    let round = state.current_round().map(|r| r.value()).unwrap_or(1);
    let cost = crate::config::level_entry_cost(1);
    
    let text = vec![
        Line::from(""),
        Line::from(Span::styled(format!("ROUND {}", round), Style::default().add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(format!("Entry cost: {} Moon Rocks", cost)),
        Line::from(format!("Your Moon Rocks: {}", state.moon_rocks.value())),
        Line::from(""),
        Line::from(Span::styled("[Enter] Start Round", Style::default().add_modifier(Modifier::BOLD))),
    ];
    
    let para = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Round Start "))
        .wrap(Wrap { trim: true });
    
    f.render_widget(para, area);
}

fn draw_level_screen(f: &mut Frame, area: Rect, state: &GameState, app: &App) {
    let summary = get_full_summary(state);
    
    let level_summary = match summary.level_summary {
        Some(ls) => ls,
        None => return,
    };

    // Split into top (stats + actions) and bottom (bag + history)
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(12), Constraint::Min(8)])
        .split(area);

    // Top: stats on left, actions on right
    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[0]);

    // Bottom: bag on left, history on right
    let bottom_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[1]);

    // === TOP LEFT: Level stats ===
    let health_bar = format!(
        "Health: {} / {} {}",
        level_summary.health,
        level_summary.max_health,
        "|".repeat(level_summary.health as usize)
    );
    
    let milestone_progress = format!(
        "Points: {} / {} ({:.0}%)",
        level_summary.points,
        level_summary.milestone,
        (level_summary.points as f64 / level_summary.milestone as f64 * 100.0).min(100.0)
    );

    let stats_text = vec![
        Line::from(Span::styled(
            format!("LEVEL {}", level_summary.level_number),
            Style::default().add_modifier(Modifier::BOLD)
        )),
        Line::from(""),
        Line::from(health_bar),
        Line::from(milestone_progress),
        Line::from(format!("Multiplier: {:.1}x", level_summary.multiplier)),
        Line::from(""),
        Line::from(format!("Phase: {}", level_summary.phase_name)),
    ];

    let stats = Paragraph::new(stats_text)
        .block(Block::default().borders(Borders::ALL).title(" Level Stats "));
    
    f.render_widget(stats, top_chunks[0]);

    // === TOP RIGHT: Actions ===
    let actions_text = match &state.phase {
        GamePhase::RoundInProgress(rs) => {
            match &rs.round_state.phase {
                RoundPhase::PlayingLevel(ps) => {
                    match &ps.level_state.phase {
                        LevelPhase::Drawing(_) => {
                            vec![
                                Line::from(""),
                                Line::from(app.last_draw_info.clone().unwrap_or_default()),
                                Line::from(""),
                                Line::from(Span::styled("[Enter/Space/D] Draw Orb", Style::default().add_modifier(Modifier::BOLD))),
                                Line::from(""),
                                Line::from("Reach milestone to cash out or continue."),
                            ]
                        }
                        LevelPhase::MilestoneReached(ms) => {
                            let cash_out_value = ms.cash_out_value().value();
                            let continue_value = ms.continue_value().value();
                            vec![
                                Line::from(Span::styled("MILESTONE REACHED!", Style::default().add_modifier(Modifier::BOLD))),
                                Line::from(""),
                                Line::from(format!("Cash Out: +{} Moon Rocks", cash_out_value)),
                                Line::from(format!("Continue: +{} Glitch Chips", continue_value)),
                                Line::from(""),
                                Line::from(Span::styled("[C] Cash Out", Style::default().add_modifier(Modifier::BOLD))),
                                Line::from(Span::styled("[N/Enter] Continue", Style::default().add_modifier(Modifier::BOLD))),
                            ]
                        }
                        _ => vec![Line::from("Level ended")],
                    }
                }
                _ => vec![Line::from("")]
            }
        }
        _ => vec![Line::from("")]
    };

    let actions = Paragraph::new(actions_text)
        .block(Block::default().borders(Borders::ALL).title(" Actions "));
    
    f.render_widget(actions, top_chunks[1]);

    // === BOTTOM LEFT: Orbs remaining in bag ===
    let bag_text = match &state.phase {
        GamePhase::RoundInProgress(rs) => {
            match &rs.round_state.phase {
                RoundPhase::PlayingLevel(ps) => {
                    let bag = match &ps.level_state.phase {
                        LevelPhase::Drawing(ds) => &ds.bag,
                        LevelPhase::MilestoneReached(ms) => &ms.remaining_bag,
                        _ => return,
                    };
                    
                    let orbs = bag.peek_all();
                    let mut lines = vec![
                        Line::from(format!("{} orbs remaining:", orbs.len())),
                        Line::from(""),
                    ];
                    
                    // Count orbs by type for a summary view
                    let mut bomb_count = 0;
                    let mut bomb_damage = 0u32;
                    let mut point_count = 0;
                    let mut point_total = 0u32;
                    let mut health_count = 0;
                    let mut mult_count = 0;
                    let mut other_count = 0;
                    
                    for orb_inst in orbs {
                        match &orb_inst.orb {
                            crate::orb::Orb::Bomb(d) => { bomb_count += 1; bomb_damage += *d as u32; }
                            crate::orb::Orb::Point(p) => { point_count += 1; point_total += *p as u32; }
                            crate::orb::Orb::Health(_) => { health_count += 1; }
                            crate::orb::Orb::Multiplier(_) => { mult_count += 1; }
                            _ => { other_count += 1; }
                        }
                    }
                    
                    if bomb_count > 0 {
                        lines.push(Line::from(format!("  Bombs: {} (total {} dmg)", bomb_count, bomb_damage)));
                    }
                    if point_count > 0 {
                        lines.push(Line::from(format!("  Points: {} (total {} pts)", point_count, point_total)));
                    }
                    if health_count > 0 {
                        lines.push(Line::from(format!("  Health: {}", health_count)));
                    }
                    if mult_count > 0 {
                        lines.push(Line::from(format!("  Multiplier: {}", mult_count)));
                    }
                    if other_count > 0 {
                        lines.push(Line::from(format!("  Other: {}", other_count)));
                    }
                    
                    lines
                }
                _ => vec![Line::from("No bag data")]
            }
        }
        _ => vec![Line::from("No bag data")]
    };

    let bag_widget = Paragraph::new(bag_text)
        .block(Block::default().borders(Borders::ALL).title(" Bag (Remaining) "));
    
    f.render_widget(bag_widget, bottom_chunks[0]);

    // === BOTTOM RIGHT: Draw history (consumed orbs) ===
    let history_text = match &state.phase {
        GamePhase::RoundInProgress(rs) => {
            match &rs.round_state.phase {
                RoundPhase::PlayingLevel(ps) => {
                    let history = match &ps.level_state.phase {
                        LevelPhase::Drawing(ds) => &ds.draw_history,
                        LevelPhase::MilestoneReached(ms) => &ms.draw_history,
                        _ => return,
                    };
                    
                    let mut lines = vec![
                        Line::from(format!("{} orbs drawn:", history.len())),
                        Line::from(""),
                    ];
                    
                    // Show last N draws (most recent first)
                    let max_display = 8;
                    let start = if history.len() > max_display { history.len() - max_display } else { 0 };
                    
                    for (i, record) in history.iter().skip(start).enumerate() {
                        let orb_str = format_orb(&record.orb.orb);
                        let effect_str = if record.chips_earned > 0 {
                            format!("+{}chips", record.chips_earned)
                        } else if record.moon_rocks_earned > 0 {
                            format!("+{}MR", record.moon_rocks_earned)
                        } else {
                            format!("pts:{} hp:{}", record.points_after.value(), record.health_after.value())
                        };
                        lines.push(Line::from(format!("  {}. {} -> {}", start + i + 1, orb_str, effect_str)));
                    }
                    
                    if history.is_empty() {
                        lines.push(Line::from("  (none yet)"));
                    }
                    
                    lines
                }
                _ => vec![Line::from("No history")]
            }
        }
        _ => vec![Line::from("No history")]
    };

    let history_widget = Paragraph::new(history_text)
        .block(Block::default().borders(Borders::ALL).title(" Drawn (History) "));
    
    f.render_widget(history_widget, bottom_chunks[1]);
}

/// Format an orb for display
fn format_orb(orb: &crate::orb::Orb) -> String {
    match orb {
        crate::orb::Orb::Bomb(d) => format!("Bomb({})", d),
        crate::orb::Orb::Point(p) => format!("Pts({})", p),
        crate::orb::Orb::Health(h) => format!("HP({})", h),
        crate::orb::Orb::Multiplier(m) => format!("Mult({:.1})", m),
        crate::orb::Orb::PointsPerAnyOrb(v) => format!("PtsPerOrb({})", v),
        crate::orb::Orb::PointsPerBombPulled(v) => format!("PtsPerBomb({})", v),
        crate::orb::Orb::GlitchChips(c) => format!("Chips({})", c),
        crate::orb::Orb::MoonRocks(m) => format!("MR({})", m),
    }
}

fn draw_shop_screen(f: &mut Frame, area: Rect, state: &GameState, app: &mut App) {
    let (chips, next_level_cost) = match &state.phase {
        GamePhase::RoundInProgress(rs) => {
            match &rs.round_state.phase {
                RoundPhase::Shopping(ss) => (ss.available_chips.value(), ss.next_level_cost),
                _ => (0, 0),
            }
        }
        _ => (0, 0),
    };

    let shop_state = match &state.phase {
        GamePhase::RoundInProgress(rs) => &rs.round_state.shop_state,
        _ => return,
    };

    // Split into header, items, and footer
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(area);

    // Shop header
    let header_text = format!(
        "SHOP | Glitch Chips: {} | Next Level Cost: {} MR",
        chips, next_level_cost
    );
    let header = Paragraph::new(header_text)
        .style(Style::default().add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(header, chunks[0]);

    // Shop items
    let items: Vec<ListItem> = ShopCatalog::all_items()
        .iter()
        .map(|item| {
            let price = shop_state.current_price(item);
            let affordable = chips >= price;
            let style = if affordable {
                Style::default()
            } else {
                Style::default().add_modifier(Modifier::DIM)
            };
            let tier_marker = match item.tier {
                ShopTier::Common => "[C]",
                ShopTier::Rare => "[R]",
                ShopTier::Cosmic => "[*]",
            };
            ListItem::new(format!(
                "{} {} - {} chips | {}",
                tier_marker, item.name, price, item.description
            ))
            .style(style)
        })
        .collect();

    let items_list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" Items "))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("> ");

    f.render_stateful_widget(items_list, chunks[1], &mut app.shop_selection);

    // Shop footer
    let footer_text = "[Enter] Purchase | [E] Exit Shop | [j/k] Navigate";
    let footer = Paragraph::new(footer_text)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(footer, chunks[2]);
}

fn draw_round_end_screen(f: &mut Frame, area: Rect, _state: &GameState) {
    let text = vec![
        Line::from(""),
        Line::from("Round ended"),
        Line::from(""),
    ];
    
    let para = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Round End "));
    
    f.render_widget(para, area);
}

fn draw_between_rounds_screen(f: &mut Frame, area: Rect, _state: &GameState, between: &crate::game::state::BetweenRoundsState) {
    let net = between.round_outcome.net_moon_rocks();
    let sign = if net >= 0 { "+" } else { "" };
    
    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("ROUND {} COMPLETE!", between.completed_round.value()),
            Style::default().add_modifier(Modifier::BOLD)
        )),
        Line::from(""),
        Line::from(format!("Net Moon Rocks: {}{}", sign, net)),
        Line::from(format!("Total Moon Rocks: {}", between.current_moon_rocks.value())),
        Line::from(""),
        Line::from(format!("Next Round: {}", between.next_round.value())),
        Line::from(""),
        Line::from(Span::styled("[Enter] Start Next Round", Style::default().add_modifier(Modifier::BOLD))),
    ];
    
    let para = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Between Rounds "));
    
    f.render_widget(para, area);
}

fn draw_game_over_screen(f: &mut Frame, area: Rect, game_over: &crate::game::state::GameOverState) {
    let text = vec![
        Line::from(""),
        Line::from(Span::styled("GAME COMPLETE!", Style::default().add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(format!("Final Score: {} Moon Rocks", game_over.final_score.value())),
        Line::from(""),
        Line::from("Stats:"),
        Line::from(format!("  Rounds completed: {}", game_over.game_stats.rounds_completed)),
        Line::from(format!("  Total levels: {}", game_over.game_stats.total_levels_completed)),
        Line::from(format!("  Total points: {}", game_over.game_stats.total_points_earned)),
        Line::from(format!("  Total orbs drawn: {}", game_over.game_stats.total_orbs_drawn)),
        Line::from(format!("  Best round net: {}", game_over.game_stats.best_round_net)),
        Line::from(format!("  Best level points: {}", game_over.game_stats.best_level_points)),
        Line::from(""),
        Line::from(Span::styled("[Enter] New Game | [Q] Quit", Style::default().add_modifier(Modifier::BOLD))),
    ];
    
    let para = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Game Over "));
    
    f.render_widget(para, area);
}

fn draw_bankrupt_screen(f: &mut Frame, area: Rect, bankrupt: &crate::game::state::BankruptState) {
    let text = vec![
        Line::from(""),
        Line::from(Span::styled("BANKRUPT!", Style::default().add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(format!("You ran out of Moon Rocks at Round {}", bankrupt.bankrupt_round.value())),
        Line::from(format!("Final Moon Rocks: {}", bankrupt.final_moon_rocks.value())),
        Line::from(""),
        Line::from("(Not eligible for leaderboard)"),
        Line::from(""),
        Line::from(Span::styled("[Enter] New Game | [Q] Quit", Style::default().add_modifier(Modifier::BOLD))),
    ];
    
    let para = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Bankrupt "));
    
    f.render_widget(para, area);
}

fn draw_effect_log(f: &mut Frame, area: Rect, app: &App) {
    let items: Vec<Line> = app.effect_log.iter().map(|s| Line::from(s.as_str())).collect();
    
    let para = Paragraph::new(items)
        .block(Block::default().borders(Borders::ALL).title(" Log "))
        .wrap(Wrap { trim: true });
    
    f.render_widget(para, area);
}

fn draw_footer(f: &mut Frame, area: Rect, app: &App) {
    let footer_text = format!("{}\n[Q] Quit", app.message);
    
    let footer = Paragraph::new(footer_text)
        .block(Block::default().borders(Borders::ALL));
    
    f.render_widget(footer, area);
}

// =============================================================================
// MAIN RUN LOOP
// =============================================================================

/// Run the TUI application
pub fn run() -> io::Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app
    let mut app = App::new();

    // Main loop
    let result = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| draw(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                app.handle_key(key.code);
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}
