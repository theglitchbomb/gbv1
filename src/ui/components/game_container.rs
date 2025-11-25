//! GameContainer Component
//!
//! Main container component that composes all UI components

use dioxus::prelude::*;
use super::*;

/// Content panel type
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ContentPanel {
    #[default]
    Profit,
    Probability,
    Log,
    Shop,
    MatrixWarning,
    CashOutConfirmation,
}

/// Props for GameContainer content
#[derive(Debug, Clone, Default)]
pub struct GameContainerProps {
    // Header
    pub moon_rocks: u32,
    pub animation_color: AnimationColor,
    pub can_reset: bool,
    
    // Stats
    pub chips: u32,
    pub multiplier: f64,
    pub level: u8,
    pub points: u32,
    pub milestone: u32,
    pub health: u8,
    
    // State flags
    pub is_shaking: bool,
    pub show_red_flash: bool,
    pub active_tab: ActiveTab,
    pub content_panel: ContentPanel,
    
    // Action button state
    pub phase: GamePhaseUI,
    pub buttons_cooldown: bool,
    pub showing_confirmation: bool,
    pub can_start_game: bool,
    pub can_pull_orb: bool,
    pub can_cash_out: bool,
    pub can_enter_shop: bool,
    pub can_proceed: bool,
    pub current_points: u32,
    pub entry_cost: u32,
    pub next_level_cost: u32,
    pub glowing_button_id: Option<String>,
    
    // Cash out phase
    pub cash_out_phase: CashOutPhase,
    pub cumulative_cost: u32,
    
    // Content data
    pub point_history: Vec<PointHistoryEntry>,
    pub category_stats: Vec<CategoryStats>,
    pub log_entries: Vec<LogEntry>,
    pub shop_items: Vec<ShopItemData>,
    pub hover_hint: Option<String>,
}

/// Main GameContainer component - composes all UI
#[component]
pub fn GameContainer(
    props: GameContainerProps,
    // Event handlers
    on_skip_to_victory: EventHandler<()>,
    on_reset: EventHandler<()>,
    on_tab_change: EventHandler<ActiveTab>,
    on_start_game: EventHandler<()>,
    on_pull_orb: EventHandler<()>,
    on_cash_out: EventHandler<()>,
    on_enter_shop: EventHandler<()>,
    on_next_level: EventHandler<()>,
    on_cash_out_confirm: EventHandler<()>,
    on_cash_out_cancel: EventHandler<()>,
    on_accept_disarray: EventHandler<()>,
    on_cache_out_from_warning: EventHandler<()>,
    on_orb_hover: EventHandler<(OrbTypeUI, u32)>,
    on_orb_leave: EventHandler<()>,
    on_shop_purchase: EventHandler<String>,
) -> Element {
    let container_class = if props.is_shaking {
        "game-container shake"
    } else {
        "game-container"
    };
    
    let total_available: usize = props.category_stats.iter().map(|s| s.available).sum();
    let is_shop_open = props.phase == GamePhaseUI::Marketplace || props.phase == GamePhaseUI::Confirmation;

    rsx! {
        div { class: "{container_class}",
            // Header
            GlitchHeader {
                moon_rocks: props.moon_rocks,
                animation_color: props.animation_color,
                can_reset: props.can_reset,
                on_skip_to_victory: on_skip_to_victory,
                on_reset: on_reset,
            }
            
            // Player stats
            PlayerStatsSection {
                chips: props.chips,
                multiplier: props.multiplier,
                level: props.level,
                points: props.points,
                milestone: props.milestone,
                health: props.health,
            }
            
            // Main content panel
            div { class: "content-panel",
                match props.content_panel {
                    ContentPanel::MatrixWarning => rsx! {
                        MatrixDisarrayWarning {
                            player_points: props.current_points,
                            on_accept: on_accept_disarray,
                            on_cache_out: on_cache_out_from_warning,
                        }
                    },
                    ContentPanel::CashOutConfirmation => rsx! {
                        CashOutConfirmation {
                            points: props.current_points,
                            phase: props.cash_out_phase,
                            on_confirm: on_cash_out_confirm,
                            on_cancel: on_cash_out_cancel,
                        }
                    },
                    ContentPanel::Profit => rsx! {
                        ProfitLossPanel {
                            points: props.points,
                            cumulative_cost: props.cumulative_cost,
                            point_history: props.point_history.clone(),
                            milestone: props.milestone,
                        }
                    },
                    ContentPanel::Probability => rsx! {
                        OrbBagSection {
                            is_active: props.phase == GamePhaseUI::Level || props.phase == GamePhaseUI::Confirmation,
                            total_available: total_available,
                            category_stats: props.category_stats.clone(),
                            hover_hint: props.hover_hint.clone(),
                            on_orb_hover: on_orb_hover,
                            on_orb_leave: on_orb_leave,
                        }
                    },
                    ContentPanel::Log => rsx! {
                        GameLogSection {
                            log_entries: props.log_entries.clone(),
                        }
                    },
                    ContentPanel::Shop => rsx! {
                        MarketplaceView {
                            is_open: is_shop_open,
                            chips: props.chips,
                            items: props.shop_items.clone(),
                            is_level_complete: props.phase == GamePhaseUI::Confirmation,
                            on_purchase: on_shop_purchase,
                            glowing_item_id: None,
                            buttons_cooldown: props.buttons_cooldown,
                        }
                    },
                }
            }
            
            // Tab selector
            TabViewSelector {
                active_tab: props.active_tab,
                on_tab_change: on_tab_change,
                disabled: props.showing_confirmation,
            }
            
            // Action buttons
            ActionButtons {
                phase: props.phase,
                buttons_cooldown: props.buttons_cooldown,
                showing_confirmation: props.showing_confirmation,
                can_start_game: props.can_start_game,
                can_pull_orb: props.can_pull_orb,
                can_cash_out: props.can_cash_out,
                can_enter_shop: props.can_enter_shop,
                can_proceed: props.can_proceed,
                current_points: props.current_points,
                entry_cost: props.entry_cost,
                next_level_cost: props.next_level_cost,
                glowing_button_id: props.glowing_button_id.clone(),
                on_start_game: on_start_game,
                on_pull_orb: on_pull_orb,
                on_cash_out: on_cash_out,
                on_enter_shop: on_enter_shop,
                on_next_level: on_next_level,
            }
            
            // Red flash overlay
            if props.show_red_flash {
                div { class: "red-flash-overlay" }
            }
        }
    }
}
