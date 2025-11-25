//! Shop system for purchasing orbs between levels.
//!
//! The shop provides a 3-tier marketplace (Common, Rare, Cosmic)
//! where players can spend Glitch Chips to purchase orbs.

pub mod pricing;

use crate::currency::GlitchChips;
use crate::orb::Orb;

// =============================================================================
// SHOP TIER
// =============================================================================

/// The three tiers of shop items, with increasing power and cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShopTier {
    /// Common items - basic orbs, lowest cost
    Common,
    /// Rare items - stronger orbs, medium cost
    Rare,
    /// Cosmic items - powerful orbs, highest cost
    Cosmic,
}

impl ShopTier {
    /// Get all tiers in order
    pub const fn all() -> [ShopTier; 3] {
        [ShopTier::Common, ShopTier::Rare, ShopTier::Cosmic]
    }

    /// Get the display name for this tier
    pub const fn name(&self) -> &'static str {
        match self {
            ShopTier::Common => "Common",
            ShopTier::Rare => "Rare",
            ShopTier::Cosmic => "Cosmic",
        }
    }
}

// =============================================================================
// SHOP ITEM ID
// =============================================================================

/// Unique identifier for a shop item.
/// Used to track prices independently per item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShopItemId(pub u8);

impl ShopItemId {
    pub const fn new(id: u8) -> Self {
        Self(id)
    }
}

// =============================================================================
// SHOP ITEM DEFINITION
// =============================================================================

/// Definition of an item available in the shop.
/// This is the static catalog entry, not the dynamic state.
#[derive(Debug, Clone, PartialEq)]
pub struct ShopItemDef {
    /// Unique identifier
    pub id: ShopItemId,
    /// Display name
    pub name: &'static str,
    /// Description of the effect
    pub description: &'static str,
    /// Which tier this item belongs to
    pub tier: ShopTier,
    /// The orb that will be added to the bag
    pub orb: Orb,
    /// Base cost in Glitch Chips (before price scaling)
    pub base_cost: u32,
}

impl ShopItemDef {
    /// Create a new shop item definition
    pub const fn new(
        id: ShopItemId,
        name: &'static str,
        description: &'static str,
        tier: ShopTier,
        orb: Orb,
        base_cost: u32,
    ) -> Self {
        Self {
            id,
            name,
            description,
            tier,
            orb,
            base_cost,
        }
    }
}

// =============================================================================
// SHOP CATALOG - All available items
// =============================================================================

/// The complete catalog of all shop items.
/// This is static data that doesn't change during the game.
pub struct ShopCatalog;

impl ShopCatalog {
    /// Get all shop items in the catalog
    pub fn all_items() -> &'static [ShopItemDef] {
        todo!("Implement catalog - return static slice of all 13 items")
    }

    /// Get items by tier
    pub fn items_by_tier(tier: ShopTier) -> Vec<&'static ShopItemDef> {
        todo!("Implement tier filtering")
    }

    /// Get a specific item by ID
    pub fn get_item(id: ShopItemId) -> Option<&'static ShopItemDef> {
        todo!("Implement item lookup")
    }

    /// Get the number of items in the catalog
    pub fn item_count() -> usize {
        13 // As per spec: 7 common + 4 rare + 2 cosmic
    }

    /// Get common tier items (7 items)
    pub fn common_items() -> Vec<&'static ShopItemDef> {
        Self::items_by_tier(ShopTier::Common)
    }

    /// Get rare tier items (4 items)
    pub fn rare_items() -> Vec<&'static ShopItemDef> {
        Self::items_by_tier(ShopTier::Rare)
    }

    /// Get cosmic tier items (2 items)
    pub fn cosmic_items() -> Vec<&'static ShopItemDef> {
        Self::items_by_tier(ShopTier::Cosmic)
    }
}

// =============================================================================
// SHOP STATE - Dynamic pricing and purchase tracking
// =============================================================================

/// Dynamic shop state that tracks purchases and price scaling.
/// Resets at the start of each round.
#[derive(Debug, Clone)]
pub struct ShopState {
    /// Number of times each item has been purchased this round
    /// Used to calculate current price
    purchase_counts: std::collections::HashMap<ShopItemId, u32>,
}

impl ShopState {
    /// Create a new shop state (start of round)
    pub fn new() -> Self {
        Self {
            purchase_counts: std::collections::HashMap::new(),
        }
    }

    /// Get the number of times an item has been purchased
    pub fn purchase_count(&self, item_id: ShopItemId) -> u32 {
        self.purchase_counts.get(&item_id).copied().unwrap_or(0)
    }

    /// Get the current price of an item (after scaling)
    pub fn current_price(&self, item: &ShopItemDef) -> u32 {
        pricing::calculate_price(item.base_cost, self.purchase_count(item.id))
    }

    /// Check if player can afford an item
    pub fn can_afford(&self, item: &ShopItemDef, chips: GlitchChips) -> bool {
        chips.can_afford(self.current_price(item))
    }

    /// Record a purchase (increments count for price scaling)
    pub fn record_purchase(&mut self, item_id: ShopItemId) {
        *self.purchase_counts.entry(item_id).or_insert(0) += 1;
    }

    /// Reset the shop state (for new round)
    pub fn reset(&mut self) {
        self.purchase_counts.clear();
    }

    /// Get all items with their current prices
    pub fn get_priced_items(&self) -> Vec<PricedShopItem> {
        todo!("Implement priced items list")
    }
}

impl Default for ShopState {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// PRICED SHOP ITEM - Item with current price
// =============================================================================

/// A shop item with its current (scaled) price.
/// Used for display and purchase decisions.
#[derive(Debug, Clone)]
pub struct PricedShopItem {
    /// The item definition
    pub item: &'static ShopItemDef,
    /// Current price after scaling
    pub current_price: u32,
    /// Number of times previously purchased
    pub times_purchased: u32,
}

impl PricedShopItem {
    /// Create a new priced shop item
    pub fn new(item: &'static ShopItemDef, current_price: u32, times_purchased: u32) -> Self {
        Self {
            item,
            current_price,
            times_purchased,
        }
    }

    /// Check if the player can afford this item
    pub fn can_afford(&self, chips: GlitchChips) -> bool {
        chips.can_afford(self.current_price)
    }
}

// =============================================================================
// PURCHASE RESULT
// =============================================================================

/// Result of attempting to purchase a shop item
#[derive(Debug, Clone, PartialEq)]
pub enum PurchaseResult {
    /// Purchase successful
    Success {
        /// The item that was purchased
        item_id: ShopItemId,
        /// Price paid
        price_paid: u32,
        /// Remaining chips after purchase
        remaining_chips: GlitchChips,
        /// The orb added to the bag
        orb_received: Orb,
    },
    /// Not enough Glitch Chips
    InsufficientFunds {
        /// Price of the item
        price: u32,
        /// Available chips
        available: GlitchChips,
    },
    /// Item not found in catalog
    ItemNotFound(ShopItemId),
}

impl PurchaseResult {
    /// Check if the purchase was successful
    pub fn is_success(&self) -> bool {
        matches!(self, PurchaseResult::Success { .. })
    }
}

// =============================================================================
// SHOP ACTIONS
// =============================================================================

/// Actions that can be taken in the shop
#[derive(Debug, Clone, PartialEq)]
pub enum ShopAction {
    /// Purchase a specific item
    Purchase(ShopItemId),
    /// Exit the shop and continue to next level
    ExitShop,
    /// View item details (for UI)
    ViewItem(ShopItemId),
}

// =============================================================================
// SHOP TRANSITION FUNCTIONS
// =============================================================================

/// Attempt to purchase an item from the shop.
///
/// # Arguments
/// * `shop_state` - Current shop state (will be modified on success)
/// * `item_id` - ID of the item to purchase
/// * `chips` - Current Glitch Chips balance
///
/// # Returns
/// A `PurchaseResult` indicating success or failure
pub fn attempt_purchase(
    shop_state: &mut ShopState,
    item_id: ShopItemId,
    chips: GlitchChips,
) -> PurchaseResult {
    todo!("Implement purchase logic")
}

/// Get all purchasable items (items the player can currently afford)
pub fn get_affordable_items(shop_state: &ShopState, chips: GlitchChips) -> Vec<PricedShopItem> {
    todo!("Implement affordable items filter")
}

/// Get items filtered by tier
pub fn get_items_by_tier(shop_state: &ShopState, tier: ShopTier) -> Vec<PricedShopItem> {
    todo!("Implement tier filtered items")
}

// =============================================================================
// SHOP ITEM DEFINITIONS - Static catalog data
// =============================================================================

// Note: These would typically be defined as static constants.
// For now, we define the structure and the catalog function will build them.

/// Build the complete shop catalog
/// Called once at initialization
pub fn build_catalog() -> Vec<ShopItemDef> {
    todo!("Implement catalog building - all 13 items")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shop_tier_all() {
        let tiers = ShopTier::all();
        assert_eq!(tiers.len(), 3);
    }

    #[test]
    fn test_shop_state_new() {
        let state = ShopState::new();
        assert_eq!(state.purchase_count(ShopItemId::new(0)), 0);
    }
}
