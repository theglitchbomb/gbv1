//! PlayerStatsSection Component
//!
//! Displays player stats: chips, multiplier, level, points progress, and health

use dioxus::prelude::*;
use super::ChipIcon;
use super::ChipIconSize;

/// PlayerStatsSection component - displays all player stats
#[component]
pub fn PlayerStatsSection(
    /// Current chips
    chips: u32,
    /// Current multiplier
    multiplier: f64,
    /// Current level number
    level: u8,
    /// Current points
    points: u32,
    /// Points milestone for current level
    milestone: u32,
    /// Current health
    health: u8,
    /// Max health
    #[props(default = 5)]
    max_health: u8,
) -> Element {
    let points_progress = if milestone > 0 {
        ((points as f64 / milestone as f64) * 100.0).min(100.0)
    } else {
        0.0
    };
    
    let health_progress = ((health as f64 / max_health as f64) * 100.0).min(100.0);

    rsx! {
        div { class: "player-stats",
            div { class: "player-stats-title", "GLITCHBOMB" }
            
            // Stats grid: Chips, Mult, Level
            div { class: "player-stats-grid",
                // Chips
                div { class: "stat-item",
                    div { class: "stat-value-row",
                        span { class: "stat-value chips", "{chips}" }
                        ChipIcon { size: ChipIconSize::Md, class: "stat-value chips".to_string() }
                    }
                    div { class: "stat-label", "GLITCH CHIPS" }
                }
                
                // Multiplier
                div { class: "stat-item",
                    div { class: "stat-value mult", "{multiplier:.1}x" }
                    div { class: "stat-label", "MULT" }
                }
                
                // Level
                div { class: "stat-item",
                    div { class: "stat-value level", "{level}" }
                    div { class: "stat-label", "LEVEL" }
                }
            }
            
            // Points progress bar
            div { class: "progress-container",
                div { class: "progress-label points", "POINTS {points}/{milestone}" }
                div { class: "progress-bar",
                    div {
                        class: "progress-fill",
                        style: "width: {points_progress}%",
                    }
                }
            }
            
            // Health progress bar
            div { class: "progress-container",
                div { class: "progress-label health", "HEALTH {health}/{max_health}" }
                div { class: "progress-bar",
                    div {
                        class: "progress-fill",
                        style: "width: {health_progress}%",
                    }
                }
            }
        }
    }
}
