//! ActionButtons Component
//!
//! Container for game action buttons that appear based on game state

use dioxus::prelude::*;
use super::{SingleActionButton, ChipIcon, ChipIconSize};

/// Game phase for action button display
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum GamePhaseUI {
    #[default]
    Menu,
    Level,
    Confirmation,
    Marketplace,
    Victory,
    GameOver,
}

/// ActionButtons component - displays contextual action buttons
#[component]
pub fn ActionButtons(
    /// Current game phase
    phase: GamePhaseUI,
    /// Whether buttons are in cooldown
    #[props(default = false)]
    buttons_cooldown: bool,
    /// Whether showing confirmation dialog
    #[props(default = false)]
    showing_confirmation: bool,
    /// Whether player can afford to start game
    #[props(default = true)]
    can_start_game: bool,
    /// Whether player can pull an orb
    #[props(default = false)]
    can_pull_orb: bool,
    /// Whether player can cash out
    #[props(default = false)]
    can_cash_out: bool,
    /// Whether player can enter shop
    #[props(default = false)]
    can_enter_shop: bool,
    /// Whether player can proceed to next level
    #[props(default = false)]
    can_proceed: bool,
    /// Current points for cash out display
    #[props(default = 0)]
    current_points: u32,
    /// Entry cost for start game
    #[props(default = 0)]
    entry_cost: u32,
    /// Next level cost
    #[props(default = 0)]
    next_level_cost: u32,
    /// ID of currently glowing button
    #[props(default)]
    glowing_button_id: Option<String>,
    /// Handler for start game
    on_start_game: EventHandler<()>,
    /// Handler for pull orb
    on_pull_orb: EventHandler<()>,
    /// Handler for cash out request
    on_cash_out: EventHandler<()>,
    /// Handler for enter shop
    on_enter_shop: EventHandler<()>,
    /// Handler for next level
    on_next_level: EventHandler<()>,
) -> Element {
    let is_glowing = |id: &str| -> bool {
        glowing_button_id.as_ref().map_or(false, |gid| gid == id)
    };

    rsx! {
        div { class: "action-buttons",
            // Victory - Play Again
            if phase == GamePhaseUI::Victory && can_start_game {
                SingleActionButton {
                    label: "CONGRATS YOU WIN! PLAY AGAIN?".to_string(),
                    on_click: on_start_game,
                    is_enabled: !buttons_cooldown && !showing_confirmation,
                    is_glowing: is_glowing("startGame"),
                    subtitle: Some(format!("(-{})", entry_cost)),
                }
            }
            
            // Menu or GameOver - Start Game
            if (phase == GamePhaseUI::Menu || phase == GamePhaseUI::GameOver) && can_start_game {
                SingleActionButton {
                    label: "START GAME".to_string(),
                    on_click: on_start_game,
                    is_enabled: !buttons_cooldown && !showing_confirmation,
                    is_glowing: is_glowing("startGame"),
                    subtitle: if phase == GamePhaseUI::GameOver {
                        Some(format!("(-{})", entry_cost))
                    } else {
                        None
                    },
                }
            }
            
            // Cash Out button
            if can_cash_out {
                SingleActionButton {
                    label: "CACHE OUT".to_string(),
                    on_click: on_cash_out,
                    is_enabled: !showing_confirmation,
                    is_glowing: false,
                    subtitle: Some(format!("(+{})", current_points)),
                }
            }
            
            // Pull Orb button
            if can_pull_orb && phase == GamePhaseUI::Level {
                SingleActionButton {
                    label: "PULL ORB".to_string(),
                    on_click: on_pull_orb,
                    is_enabled: !buttons_cooldown && !showing_confirmation,
                    is_glowing: is_glowing("pullOrb"),
                }
            }
            
            // Enter Shop button
            if can_enter_shop {
                div { class: "button-3d-wrapper",
                    button {
                        class: if is_glowing("enterShop") { "button-3d glowing" } else { "button-3d" },
                        disabled: buttons_cooldown || showing_confirmation,
                        onclick: move |_| {
                            if !buttons_cooldown && !showing_confirmation {
                                on_enter_shop.call(());
                            }
                        },
                        div { class: "button-content",
                            div { class: "button-label", "ENTER SHOP" }
                            div { class: "button-subtitle",
                                "(+{current_points} "
                                ChipIcon { size: ChipIconSize::Lg, class: "inline".to_string() }
                                ")"
                            }
                        }
                    }
                }
            }
            
            // Next Level button
            if can_proceed && phase == GamePhaseUI::Marketplace {
                SingleActionButton {
                    label: "NEXT LEVEL".to_string(),
                    on_click: on_next_level,
                    is_enabled: !buttons_cooldown && !showing_confirmation,
                    is_glowing: is_glowing("nextLevel"),
                    subtitle: Some(format!("(-{})", next_level_cost)),
                }
            }
        }
    }
}
