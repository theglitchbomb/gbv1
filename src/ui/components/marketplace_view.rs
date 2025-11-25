//! MarketplaceView Component
//!
//! Displays the shop with purchasable items

use dioxus::prelude::*;
use super::{ChipIcon, ChipIconSize};

/// Shop tier for item display
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShopTierUI {
    Common,
    Rare,
    Cosmic,
}

impl ShopTierUI {
    pub fn border_class(&self) -> &'static str {
        match self {
            ShopTierUI::Common => "tier-common",
            ShopTierUI::Rare => "tier-rare",
            ShopTierUI::Cosmic => "tier-cosmic",
        }
    }
}

/// Orb display info for shop items
#[derive(Debug, Clone, PartialEq)]
pub struct OrbDisplayInfo {
    pub icon: String,
    pub text: String,
    pub color_class: String,
    pub border_class: String,
    pub is_chip_orb: bool,
}

/// Shop item data for display
#[derive(Debug, Clone, PartialEq)]
pub struct ShopItemData {
    pub id: String,
    pub name: String,
    pub tier: ShopTierUI,
    pub current_cost: u32,
    pub base_cost: u32,
    pub purchase_count: u32,
    pub orb_display: Option<OrbDisplayInfo>,
    pub is_available: bool,
    pub can_purchase: bool,
}

/// MarketplaceView component - displays shop
#[component]
pub fn MarketplaceView(
    /// Whether shop is open
    is_open: bool,
    /// Current chips balance
    chips: u32,
    /// Shop items to display
    items: Vec<ShopItemData>,
    /// Current phase for title display
    #[props(default = false)]
    is_level_complete: bool,
    /// Handler for purchase
    on_purchase: EventHandler<String>,
    /// ID of currently glowing button
    #[props(default)]
    glowing_item_id: Option<String>,
    /// Whether buttons are in cooldown
    #[props(default = false)]
    buttons_cooldown: bool,
) -> Element {
    let panel_class = if is_open {
        "marketplace-view"
    } else {
        "marketplace-view closed"
    };
    
    let title = if is_level_complete {
        "LEVEL COMPLETE!"
    } else if is_open {
        "ORB SHOP"
    } else {
        "ORB SHOP (CLOSED)"
    };

    rsx! {
        div { class: "{panel_class}",
            // Header
            div { class: "marketplace-header",
                h2 { class: "marketplace-title", "{title}" }
                div { class: "marketplace-balance",
                    "BALANCE: "
                    span { "{chips}" }
                    ChipIcon { size: ChipIconSize::Md }
                }
            }
            
            // Shop grid
            div { class: "shop-grid",
                for item in items.iter() {
                    ShopItemCard {
                        item: item.clone(),
                        is_open: is_open,
                        is_glowing: glowing_item_id.as_ref().map_or(false, |id| id == &item.id),
                        buttons_cooldown: buttons_cooldown,
                        on_purchase: on_purchase,
                    }
                }
            }
        }
    }
}

/// Individual shop item card
#[component]
fn ShopItemCard(
    item: ShopItemData,
    is_open: bool,
    is_glowing: bool,
    buttons_cooldown: bool,
    on_purchase: EventHandler<String>,
) -> Element {
    let is_enabled = is_open && item.is_available && item.can_purchase && !buttons_cooldown;
    
    let mut item_class = format!("shop-item {}", item.tier.border_class());
    if is_glowing {
        item_class.push_str(" glowing");
    }
    
    let item_id = item.id.clone();

    rsx! {
        button {
            class: "{item_class}",
            disabled: !is_enabled,
            onclick: move |_| {
                if is_enabled {
                    on_purchase.call(item_id.clone());
                }
            },
            
            // Purchase count badge
            if item.purchase_count > 0 {
                div { class: "shop-item-badge", "{item.purchase_count}x" }
            }
            
            div { class: "shop-item-content",
                if !item.is_available {
                    // Placeholder
                    div { class: "shop-item-placeholder",
                        div { class: "shop-item-placeholder-icon", "×" }
                    }
                } else {
                    // Item details
                    div { class: "shop-item-details",
                        // Name
                        if !item.name.is_empty() {
                            div { class: "shop-item-name", "{item.name}" }
                        }
                        
                        // Orb display
                        if let Some(orb) = &item.orb_display {
                            div { class: "shop-item-orb-display",
                                div { 
                                    class: "shop-item-orb-card {orb.border_class}",
                                    div { class: "shop-item-orb-icon", "{orb.icon}" }
                                    if orb.is_chip_orb {
                                        div { class: "shop-item-orb-text {orb.color_class}",
                                            span { "{orb.text}" }
                                            ChipIcon { size: ChipIconSize::Sm }
                                        }
                                    } else {
                                        div { class: "shop-item-orb-text {orb.color_class}", "{orb.text}" }
                                    }
                                }
                            }
                        }
                        
                        // Price section
                        div { class: "shop-item-price-section",
                            div {}
                            div { class: "shop-item-price",
                                if item.is_available && item.current_cost > 0 {
                                    if item.purchase_count > 0 {
                                        div { class: "shop-item-base-price", "{item.base_cost}" }
                                    }
                                    div { class: "shop-item-current-price", "{item.current_cost}" }
                                    ChipIcon { size: ChipIconSize::Md }
                                } else if !item.is_available && item.current_cost == 0 {
                                    div { class: "shop-item-closed", "CLOSED" }
                                } else if !item.is_available {
                                    div { class: "shop-item-closed", "LOCKED" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Helper to create placeholder items when shop is closed
pub fn create_placeholder_items() -> Vec<ShopItemData> {
    let mut items = Vec::new();
    
    // 3 common placeholders
    for i in 0..3 {
        items.push(ShopItemData {
            id: format!("placeholder_common_{}", i),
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
    
    // 2 rare placeholders
    for i in 0..2 {
        items.push(ShopItemData {
            id: format!("placeholder_rare_{}", i),
            name: String::new(),
            tier: ShopTierUI::Rare,
            current_cost: 0,
            base_cost: 0,
            purchase_count: 0,
            orb_display: None,
            is_available: false,
            can_purchase: false,
        });
    }
    
    // 1 cosmic placeholder
    items.push(ShopItemData {
        id: "placeholder_cosmic_0".to_string(),
        name: String::new(),
        tier: ShopTierUI::Cosmic,
        current_cost: 0,
        base_cost: 0,
        purchase_count: 0,
        orb_display: None,
        is_available: false,
        can_purchase: false,
    });
    
    items
}
