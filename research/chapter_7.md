# Chapter 7: Shop System

## Overview

The shop system provides a marketplace where players can spend GlitchChips (earned by continuing past milestones) to purchase additional orbs that will be added to their bag for subsequent levels.

**Location**: `src/shop/mod.rs`, `src/shop/pricing.rs`

## Shop Tiers

**Location**: `src/shop/mod.rs:16-40`

```rust
pub enum ShopTier {
    Common,    // Basic orbs, lowest cost
    Rare,      // Stronger orbs, medium cost
    Cosmic,    // Powerful orbs, highest cost
}
```

| Tier | Item Count | Characteristics |
|------|------------|-----------------|
| Common | 7 | Basic orbs, affordable |
| Rare | 4 | Better values, moderate cost |
| Cosmic | 2 | Premium items, expensive |

## Shop Item Definition

**Location**: `src/shop/mod.rs:57-98`

```rust
pub struct ShopItemDef {
    pub id: ShopItemId,
    pub name: &'static str,
    pub description: &'static str,
    pub tier: ShopTier,
    pub orb: Orb,               // What orb the player receives
    pub base_cost: u32,         // Base price in GlitchChips
}
```

## Shop Catalog

**Location**: `src/shop/mod.rs:105-146`, `src/shop/mod.rs:370-480`

The catalog contains all 13 shop items (static data):

### Common Tier (7 items)

| ID | Name | Orb | Base Cost |
|----|------|-----|-----------|
| 0 | POINTS +5 | `Point(5)` | 5 |
| 1 | POINTS +7 | `Point(7)` | 8 |
| 2 | CHIPS +15 | `GlitchChips(15)` | 5 |
| 3 | MOONROCKS +15 | `MoonRocks(15)` | 8 |
| 4 | POINTS PER BOMB | `PointsPerBombPulled(4)` | 6 |
| 5 | HEALTH +1 | `Health(1)` | 9 |
| 6 | MULTIPLIER +0.5x | `Multiplier(0.5)` | 9 |

### Rare Tier (4 items)

| ID | Name | Orb | Base Cost |
|----|------|-----|-----------|
| 7 | POINTS +8 | `Point(8)` | 11 |
| 8 | POINTS +9 | `Point(9)` | 13 |
| 9 | MULTIPLIER +1.0x | `Multiplier(1.0)` | 14 |
| 10 | MULTIPLIER +1.5x | `Multiplier(1.5)` | 16 |

### Cosmic Tier (2 items)

| ID | Name | Orb | Base Cost |
|----|------|-----|-----------|
| 11 | HEALTH +3 | `Health(3)` | 21 |
| 12 | MOONROCKS +40 | `MoonRocks(40)` | 23 |

### Catalog Access

```rust
impl ShopCatalog {
    pub fn all_items() -> &'static [ShopItemDef]
    pub fn items_by_tier(tier: ShopTier) -> Vec<&'static ShopItemDef>
    pub fn get_item(id: ShopItemId) -> Option<&'static ShopItemDef>
    pub fn item_count() -> usize                    // 13
    pub fn common_items() -> Vec<&'static ShopItemDef>  // 7 items
    pub fn rare_items() -> Vec<&'static ShopItemDef>    // 4 items
    pub fn cosmic_items() -> Vec<&'static ShopItemDef>  // 2 items
}
```

## Dynamic Pricing

**Location**: `src/shop/pricing.rs`

Prices increase by **20%** after each purchase of the same item, compounding from the previous rounded price.

### Price Calculation

**Location**: `src/shop/pricing.rs:23-29`

```rust
pub fn calculate_price(base_cost: u32, purchase_count: u32) -> u32 {
    let mut price = base_cost;
    for _ in 0..purchase_count {
        price = ((price as f64) * SHOP_PRICE_INCREASE_RATE).ceil() as u32;
    }
    price
}
```

Where `SHOP_PRICE_INCREASE_RATE = 1.2` (from `config.rs`)

### Example Price Progression (base cost 5)

| Purchase # | Price | Calculation |
|------------|-------|-------------|
| 1st | 5 | Base price |
| 2nd | 6 | ceil(5 × 1.2) = 6 |
| 3rd | 8 | ceil(6 × 1.2) = 8 |
| 4th | 10 | ceil(8 × 1.2) = 10 |
| 5th | 12 | ceil(10 × 1.2) = 12 |
| 6th | 15 | ceil(12 × 1.2) = 15 |
| 7th | 18 | ceil(15 × 1.2) = 18 |
| 8th | 22 | ceil(18 × 1.2) = 22 |

### Pricing Utilities

**Location**: `src/shop/pricing.rs:32-63`

```rust
// Price after N purchases (preview)
pub fn preview_price_after_n_purchases(base_cost: u32, n_purchases: u32) -> u32

// Total cost of N purchases from 0
pub fn cumulative_cost(base_cost: u32, n_purchases: u32) -> u32

// How many times can item be purchased with budget
pub fn max_purchases_with_budget(base_cost: u32, current_purchases: u32, budget: u32) -> u32
```

### Price History Tracking

**Location**: `src/shop/pricing.rs:70-107`

```rust
pub struct PriceHistory {
    pub base_cost: u32,
    pub prices: Vec<u32>,       // Prices paid at each purchase
}

impl PriceHistory {
    pub fn new(base_cost: u32) -> Self
    pub fn record_purchase(&mut self)
    pub fn total_spent(&self) -> u32
    pub fn next_price(&self) -> u32
    pub fn purchase_count(&self) -> u32
}
```

## Shop State

**Location**: `src/shop/mod.rs:154-211`

Dynamic state tracking purchases and pricing per round:

```rust
pub struct ShopState {
    purchase_counts: HashMap<ShopItemId, u32>,
}

impl ShopState {
    pub fn new() -> Self
    pub fn purchase_count(&self, item_id: ShopItemId) -> u32
    pub fn current_price(&self, item: &ShopItemDef) -> u32
    pub fn can_afford(&self, item: &ShopItemDef, chips: GlitchChips) -> bool
    pub fn record_purchase(&mut self, item_id: ShopItemId)
    pub fn reset(&mut self)                      // For new round
    pub fn get_priced_items(&self) -> Vec<PricedShopItem>
}
```

**Note**: ShopState resets at the start of each round, so prices return to base.

## Priced Shop Item

**Location**: `src/shop/mod.rs:219-243`

Item with current price for display:

```rust
pub struct PricedShopItem {
    pub item: &'static ShopItemDef,
    pub current_price: u32,
    pub times_purchased: u32,
}

impl PricedShopItem {
    pub fn can_afford(&self, chips: GlitchChips) -> bool
}
```

## Purchase Result

**Location**: `src/shop/mod.rs:250-279`

```rust
pub enum PurchaseResult {
    Success {
        item_id: ShopItemId,
        price_paid: u32,
        remaining_chips: GlitchChips,
        orb_received: Orb,
    },
    InsufficientFunds {
        price: u32,
        available: GlitchChips,
    },
    ItemNotFound(ShopItemId),
}
```

## Shop Actions

**Location**: `src/shop/mod.rs:286-294`

```rust
pub enum ShopAction {
    Purchase(ShopItemId),
    ExitShop,
    ViewItem(ShopItemId),         // For UI
}
```

## Core Purchase Function

**Location**: `src/shop/mod.rs:309-341`

```rust
pub fn attempt_purchase(
    shop_state: &mut ShopState,
    item_id: ShopItemId,
    chips: GlitchChips,
) -> PurchaseResult
```

1. Looks up item in catalog (returns `ItemNotFound` if missing)
2. Calculates current price from shop state
3. Checks affordability (returns `InsufficientFunds` if can't afford)
4. Records purchase (increments count for price scaling)
5. Returns `Success` with details

## Query Functions

**Location**: `src/shop/mod.rs:344-359`

```rust
// Get items player can afford
pub fn get_affordable_items(shop_state: &ShopState, chips: GlitchChips) -> Vec<PricedShopItem>

// Get items by tier with prices
pub fn get_items_by_tier(shop_state: &ShopState, tier: ShopTier) -> Vec<PricedShopItem>
```

## Shop Flow Diagram

```
┌─────────────────────────────────────────────────────────────┐
│                    LEVEL COMPLETE                           │
│            Player chose "Continue"                          │
│            Points → GlitchChips (1:1)                       │
└──────────────────────────┬──────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                    ENTER SHOP                               │
│  Round creates ShoppingState with:                          │
│  - available_chips = converted points + any from orbs       │
│  - shop = ShopState (tracks purchase counts)                │
│  - next_level_cost = entry cost of next level               │
└──────────────────────────┬──────────────────────────────────┘
                           │
                           ▼
                    ┌──────────────┐
                    │  Shop Loop   │◄────────────────┐
                    └──────┬───────┘                 │
                           │                         │
              ┌────────────┴────────────┐            │
              │                         │            │
         Purchase                   Exit Shop        │
              │                         │            │
              ▼                         │            │
    ┌───────────────────┐               │            │
    │ attempt_purchase  │               │            │
    │ - Check afford    │               │            │
    │ - Pay chips       │               │            │
    │ - Add orb to      │               │            │
    │   purchased_orbs  │               │            │
    │ - Price increases │───────────────┘            │
    └───────────────────┘                            │
              │                                      │
         More shopping?──────Yes─────────────────────┘
              │
              No (or can't afford anything)
              │
              ▼
┌─────────────────────────────────────────────────────────────┐
│                    EXIT SHOP                                │
│  - Pay next level entry cost (MoonRocks)                    │
│  - Build new bag: starting_bag + purchased_orbs             │
│  - Start next level with enhanced bag                       │
└─────────────────────────────────────────────────────────────┘
```

## Integration Points

### 1. Round State Machine

**Location**: `src/round/state.rs:185-223` (ShoppingState)

The Round state machine contains the shop:

```rust
pub struct ShoppingState {
    pub shop: ShopState,                 // The shop state
    pub available_chips: GlitchChips,    // Player's balance
    // ...
}
```

### 2. Round Actions

**Location**: `src/round/actions.rs:481-537`

Purchase processing in round:

```rust
RoundAction::ShopPurchase(item_id) => {
    let result = shop::attempt_purchase(&mut shopping_state.shop, item_id, chips);
    match result {
        PurchaseResult::Success { orb_received, .. } => {
            // Update chips
            // Add orb to purchased_orbs
            // Record in stats
        }
        // Handle errors
    }
}
```

### 3. Bag Building

**Location**: `src/orb/mod.rs:299-303` (PurchasedOrbs::build_bag)

When starting a new level, the bag includes purchased orbs:

```rust
pub fn build_bag(&self) -> OrbBag {
    let mut bag = OrbBag::starting_bag();      // 11 starting orbs
    bag.add_many(self.orbs.iter().cloned());   // + purchased orbs
    bag
}
```

## Strategic Considerations

1. **Multiplier orbs** increase all future point gains
2. **Chips orbs** give chips that can be spent in future shops
3. **MoonRocks orbs** directly increase score (and safety margin)
4. **Health orbs** provide survivability
5. **PointsPerBombPulled** synergizes with bomb-heavy bags
6. **Repeated purchases** become exponentially expensive

## Price Analysis

**Location**: `src/shop/pricing.rs:114-129`

```rust
// Value efficiency (higher = better value)
pub fn calculate_value_efficiency(base_cost: u32, purchase_count: u32, item_value: u32) -> f64

// Generate price table for documentation
pub fn generate_price_table(base_cost: u32, max_purchases: u32) -> Vec<(u32, u32)>
```
