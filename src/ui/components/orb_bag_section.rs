//! OrbBagSection Component
//!
//! Displays the orb bag/matrix with probability calculations

use dioxus::prelude::*;
use super::{ChipIcon, ChipIconSize};

/// Orb data for display
#[derive(Debug, Clone, PartialEq)]
pub struct OrbDisplayData {
    pub orb_type: OrbTypeUI,
    pub amount: u32,
    pub is_consumed: bool,
}

/// Orb type for UI display
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OrbTypeUI {
    Bomb,
    Health,
    Point,
    PointsPerAnyOrb,
    PointsPerBombPulled,
    Multiplier,
    Chips,
    MoonRocks,
}

impl OrbTypeUI {
    pub fn icon(&self) -> &'static str {
        match self {
            OrbTypeUI::Bomb => "",
            OrbTypeUI::Health => "",
            OrbTypeUI::Point => "",
            OrbTypeUI::PointsPerAnyOrb => "",
            OrbTypeUI::PointsPerBombPulled => "",
            OrbTypeUI::Multiplier => "",
            OrbTypeUI::Chips => "",
            OrbTypeUI::MoonRocks => "",
        }
    }
    
    pub fn category(&self) -> OrbCategory {
        match self {
            OrbTypeUI::Bomb => OrbCategory::Bomb,
            OrbTypeUI::Health => OrbCategory::Health,
            OrbTypeUI::Point | OrbTypeUI::PointsPerAnyOrb | OrbTypeUI::PointsPerBombPulled => OrbCategory::Points,
            OrbTypeUI::Multiplier => OrbCategory::Mult,
            OrbTypeUI::Chips | OrbTypeUI::MoonRocks => OrbCategory::Special,
        }
    }
    
    pub fn display_value(&self, amount: u32) -> String {
        match self {
            OrbTypeUI::Point => format!("{}", amount),
            OrbTypeUI::PointsPerAnyOrb => format!("{}/RC", amount),
            OrbTypeUI::PointsPerBombPulled => format!("{}/B", amount),
            OrbTypeUI::Multiplier => format!("{}x", amount),
            OrbTypeUI::MoonRocks => format!("{}", amount),
            _ => format!("{}", amount),
        }
    }
}

/// Orb category for grouping
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OrbCategory {
    Bomb,
    Health,
    Points,
    Mult,
    Special,
}

impl OrbCategory {
    pub fn icon(&self) -> &'static str {
        match self {
            OrbCategory::Bomb => "",
            OrbCategory::Health => "",
            OrbCategory::Points => "",
            OrbCategory::Mult => "",
            OrbCategory::Special => "",
        }
    }
    
    pub fn name(&self) -> &'static str {
        match self {
            OrbCategory::Bomb => "BOMBS",
            OrbCategory::Health => "HEALTH",
            OrbCategory::Points => "POINTS",
            OrbCategory::Mult => "MULT",
            OrbCategory::Special => "SPECIAL",
        }
    }
    
    pub fn css_class(&self) -> &'static str {
        match self {
            OrbCategory::Bomb => "bomb",
            OrbCategory::Health => "health",
            OrbCategory::Points => "points",
            OrbCategory::Mult => "mult",
            OrbCategory::Special => "special",
        }
    }
}

/// Category stats for display
#[derive(Debug, Clone, PartialEq)]
pub struct CategoryStats {
    pub category: OrbCategory,
    pub available: usize,
    pub total: usize,
    pub orbs: Vec<OrbDisplayData>,
}

/// OrbBagSection component - displays orb matrix
#[component]
pub fn OrbBagSection(
    /// Whether the section is active (in level or confirmation phase)
    #[props(default = true)]
    is_active: bool,
    /// Total available orbs
    total_available: usize,
    /// Category stats for each orb type
    category_stats: Vec<CategoryStats>,
    /// Current hover hint
    #[props(default)]
    hover_hint: Option<String>,
    /// Handler for orb hover
    on_orb_hover: EventHandler<(OrbTypeUI, u32)>,
    /// Handler for orb leave
    on_orb_leave: EventHandler<()>,
) -> Element {
    let section_class = if is_active {
        "orb-bag-section"
    } else {
        "orb-bag-section inactive"
    };
    
    let status_text = if is_active { "" } else { "(INACTIVE)" };
    let hint_text = hover_hint.unwrap_or_else(|| "hover for details".to_string());

    rsx! {
        div { class: "{section_class}",
            // Header
            div { class: "orb-bag-header",
                h2 { class: "orb-bag-title", 
                    "ORB MATRIX ({total_available}) {status_text}"
                }
                div { class: "orb-bag-hint", "{hint_text}" }
            }
            
            // Grid of orb types
            div { class: "orb-bag-grid",
                for stats in category_stats.iter() {
                    OrbCategoryColumn {
                        stats: stats.clone(),
                        total_available: total_available,
                        on_orb_hover: on_orb_hover,
                        on_orb_leave: on_orb_leave,
                    }
                }
            }
        }
    }
}

/// Column for a single orb category
#[component]
fn OrbCategoryColumn(
    stats: CategoryStats,
    total_available: usize,
    on_orb_hover: EventHandler<(OrbTypeUI, u32)>,
    on_orb_leave: EventHandler<()>,
) -> Element {
    let percentage = if total_available > 0 {
        (stats.available as f64 / total_available as f64 * 100.0).round() as u32
    } else {
        0
    };
    
    let is_empty = stats.available == 0;
    let column_class = if is_empty {
        "orb-type-column empty"
    } else {
        "orb-type-column"
    };
    
    let css_class = stats.category.css_class();
    let color_class = if stats.total == 0 { "text-gray-500" } else { css_class };
    
    // Clone orbs for iteration
    let orbs = stats.orbs.clone();

    rsx! {
        div { class: "{column_class}",
            // Header
            div { class: "orb-type-header",
                div { class: "orb-type-icon", "{stats.category.icon()}" }
                h3 { class: "orb-type-name {color_class}", "{stats.category.name()}" }
                span { class: "orb-type-count {color_class}", "{stats.available}/{stats.total}" }
                div { class: "orb-type-percent {color_class}", "{percentage}%" }
            }
            
            // Orb items
            if stats.total > 0 {
                div { class: "orb-items",
                    for (i, orb) in orbs.iter().enumerate() {
                        OrbItem {
                            key: "{i}",
                            orb: orb.clone(),
                            on_orb_hover: on_orb_hover,
                            on_orb_leave: on_orb_leave,
                        }
                    }
                }
            }
        }
    }
}

/// Individual orb item display
#[component]
fn OrbItem(
    orb: OrbDisplayData,
    on_orb_hover: EventHandler<(OrbTypeUI, u32)>,
    on_orb_leave: EventHandler<()>,
) -> Element {
    let item_class = if orb.is_consumed {
        "orb-item consumed"
    } else {
        "orb-item"
    };
    
    let display_value = orb.orb_type.display_value(orb.amount);
    let orb_type = orb.orb_type;
    let amount = orb.amount;
    let is_consumed = orb.is_consumed;
    let is_chip = orb.orb_type == OrbTypeUI::Chips;
    
    rsx! {
        div {
            class: "{item_class}",
            onmouseenter: move |_| {
                if !is_consumed {
                    on_orb_hover.call((orb_type, amount));
                }
            },
            onmouseleave: move |_| on_orb_leave.call(()),
            
            if is_chip {
                div { class: "orb-item-chips",
                    span { "{amount}" }
                    ChipIcon { size: ChipIconSize::Sm }
                }
            } else {
                "{display_value}"
            }
        }
    }
}
