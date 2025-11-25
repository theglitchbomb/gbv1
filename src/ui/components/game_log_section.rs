//! GameLogSection Component
//!
//! Displays the game event log with formatted entries

use dioxus::prelude::*;

/// Log entry type
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LogEntryType {
    OrbPulled,
    ShopPurchase,
    LevelChange,
    PointsConversion,
    GameEvent,
    System,
}

/// Log entry for display
#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    pub timestamp: String,
    pub entry_type: LogEntryType,
    pub formatted_content: String,
    pub css_class: String,
}

/// GameLogSection component - displays event log
#[component]
pub fn GameLogSection(
    /// Log entries to display (newest first)
    log_entries: Vec<LogEntry>,
) -> Element {
    rsx! {
        div { class: "game-log-panel",
            h2 { class: "game-log-title", "PULL LOG" }
            
            div { class: "game-log-entries",
                if log_entries.is_empty() {
                    p { class: "log-empty", "No commands executed..." }
                } else {
                    for (i, entry) in log_entries.iter().enumerate() {
                        div { 
                            key: "{i}",
                            class: "log-entry",
                            span { class: "log-timestamp", "{entry.timestamp}" }
                            span { 
                                class: "log-content {entry.css_class}",
                                dangerous_inner_html: "{entry.formatted_content}",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Helper function to format orb pull entries
pub fn format_orb_pull(orb_type: &str, amount: u32, effect_description: &str) -> (String, String) {
    let (type_class, type_label) = match orb_type {
        "health" => ("log-health", "HEALTH"),
        "point" => ("log-points", "POINTS"),
        "bomb" => ("log-bomb", "GLITCH BOMB"),
        "multiplier" => ("log-multiplier", "MULTIPLIER"),
        "points_per_anyorb" => ("log-points", "POINTS"),
        "points_per_bombpulled" => ("log-points", "POINTS"),
        "bits" | "chips" => ("log-chips", "CHIPS"),
        "glitchbytes" | "moonrocks" => ("log-moonrocks", "MOONROCKS"),
        _ => ("log-system", "SPECIAL"),
    };
    
    let content = format!(
        "<span class=\"{}\">{}></span> {}",
        type_class, type_label, effect_description
    );
    
    (content, type_class.to_string())
}

/// Helper function to format shop purchase entries
pub fn format_shop_purchase(item_name: &str, cost: u32) -> (String, String) {
    let content = format!(
        "<span class=\"log-chips\">MOD SHOP</span> > install {} > -{} chips",
        item_name, cost
    );
    (content, "log-chips".to_string())
}

/// Helper function to format level change entries
pub fn format_level_change(from_level: u8, to_level: u8, reason: &str, reward: Option<u32>) -> (String, String) {
    let (class, content) = match reason {
        "advance" => (
            "log-advance",
            format!("<span class=\"log-advance\">ADVANCE</span> > level {}", to_level)
        ),
        "complete" => (
            "log-system",
            format!("<span class=\"log-system\">SYSTEM</span> > Level {} completed!", from_level)
        ),
        "victory" => (
            "log-victory",
            format!(
                "<span class=\"log-victory\">VICTORY</span> > Level {} completed{}",
                from_level,
                reward.map_or(String::new(), |r| format!(" > +{}", r))
            )
        ),
        _ => (
            "log-system",
            format!("<span class=\"log-system\">SYSTEM</span> > Level change")
        ),
    };
    
    (content, class.to_string())
}

/// Helper function to format points conversion entries
pub fn format_points_conversion(points: u32, chips: u32, conversion_type: &str) -> (String, String) {
    let content = match conversion_type {
        "manual" => format!(
            "<span class=\"log-chips\">CHIPS</span> > Converted {} points > +{} chips",
            points, chips
        ),
        "level_end" => format!(
            "<span class=\"log-chips\">CHIPS</span> > +{} chips",
            chips
        ),
        "cash_out" => format!(
            "<span class=\"log-moonrocks\">MOONROCKS</span> > +{}",
            points
        ),
        _ => format!(
            "<span class=\"log-chips\">CHIPS</span> > Points conversion"
        ),
    };
    
    (content, "log-chips".to_string())
}

/// Helper function to format game event entries
pub fn format_game_event(event: &str, details: Option<&str>) -> (String, String) {
    let content = match event {
        "game_start" => "<span class=\"log-system\">SYSTEM</span> > Game started".to_string(),
        "game_over" => "<span class=\"log-system\">SYSTEM</span> > Game over".to_string(),
        "return_to_menu" => "<span class=\"log-system\">SYSTEM</span> > Returned to main menu".to_string(),
        "cash_out" => {
            if let Some(d) = details {
                format!("<span class=\"log-moonrocks\">MOONROCKS</span> > +{}", d)
            } else {
                "<span class=\"log-system\">SYSTEM</span> > Cashed out".to_string()
            }
        },
        _ => format!("<span class=\"log-system\">SYSTEM</span> > {}", event),
    };
    
    (content, "log-system".to_string())
}

/// Helper function to format system entries
pub fn format_system(message: &str, level: &str) -> (String, String) {
    let (class, label) = match level {
        "debug" => ("log-debug", "DEBUG"),
        "warning" => ("log-warning", "WARNING"),
        "error" => ("log-error", "ERROR"),
        _ => ("log-system", "SYSTEM"),
    };
    
    let content = format!(
        "<span class=\"{}\">{}></span> {}",
        class, label, message
    );
    
    (content, class.to_string())
}
