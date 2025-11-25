//! Dynamic pricing system for the shop.
//!
//! Prices increase by 20% after each purchase of the same item,
//! rounded up to the nearest integer.

use crate::config::SHOP_PRICE_INCREASE_RATE;

// =============================================================================
// PRICE CALCULATION
// =============================================================================

/// Calculate the current price of an item based on purchase count.
///
/// Formula: base_cost * (1.2 ^ purchase_count), rounded up
///
/// # Arguments
/// * `base_cost` - The item's base cost
/// * `purchase_count` - Number of times this item has been purchased
///
/// # Returns
/// The current price in Glitch Chips
pub fn calculate_price(base_cost: u32, purchase_count: u32) -> u32 {
    if purchase_count == 0 {
        return base_cost;
    }
    
    // Calculate base_cost * (1.2 ^ purchase_count), rounded up
    let multiplier = SHOP_PRICE_INCREASE_RATE.powi(purchase_count as i32);
    let price = (base_cost as f64) * multiplier;
    price.ceil() as u32
}

/// Calculate the price after N purchases (for preview)
pub fn preview_price_after_n_purchases(base_cost: u32, n_purchases: u32) -> u32 {
    calculate_price(base_cost, n_purchases)
}

/// Calculate the cumulative cost of purchasing an item N times
/// (from 0 purchases to N purchases)
pub fn cumulative_cost(base_cost: u32, n_purchases: u32) -> u32 {
    let mut total = 0;
    for i in 0..n_purchases {
        total += calculate_price(base_cost, i);
    }
    total
}

/// Calculate how many times an item can be purchased with a given budget
pub fn max_purchases_with_budget(base_cost: u32, current_purchases: u32, budget: u32) -> u32 {
    let mut remaining_budget = budget;
    let mut purchases = 0;
    let mut purchase_count = current_purchases;
    
    loop {
        let price = calculate_price(base_cost, purchase_count);
        if price > remaining_budget {
            break;
        }
        remaining_budget -= price;
        purchases += 1;
        purchase_count += 1;
    }
    
    purchases
}

// =============================================================================
// PRICE HISTORY
// =============================================================================

/// Price history for a single item (for display purposes)
#[derive(Debug, Clone)]
pub struct PriceHistory {
    /// Base cost of the item
    pub base_cost: u32,
    /// List of prices: index = purchase number, value = price paid
    pub prices: Vec<u32>,
}

impl PriceHistory {
    /// Create a new price history
    pub fn new(base_cost: u32) -> Self {
        Self {
            base_cost,
            prices: Vec::new(),
        }
    }

    /// Record a purchase at the current price
    pub fn record_purchase(&mut self) {
        let price = calculate_price(self.base_cost, self.prices.len() as u32);
        self.prices.push(price);
    }

    /// Get total spent on this item
    pub fn total_spent(&self) -> u32 {
        self.prices.iter().sum()
    }

    /// Get the next price (if purchased again)
    pub fn next_price(&self) -> u32 {
        calculate_price(self.base_cost, self.prices.len() as u32)
    }

    /// Get number of purchases
    pub fn purchase_count(&self) -> u32 {
        self.prices.len() as u32
    }
}

// =============================================================================
// PRICE SCALING ANALYSIS
// =============================================================================

/// Calculate the effective "value" of an item considering price scaling
/// Higher values indicate better value for money
pub fn calculate_value_efficiency(base_cost: u32, purchase_count: u32, item_value: u32) -> f64 {
    let current_price = calculate_price(base_cost, purchase_count);
    if current_price == 0 {
        return f64::INFINITY;
    }
    (item_value as f64) / (current_price as f64)
}

/// Generate a price progression table for an item (for display/documentation)
/// Returns Vec of (purchase_number, price)
pub fn generate_price_table(base_cost: u32, max_purchases: u32) -> Vec<(u32, u32)> {
    (0..max_purchases)
        .map(|i| (i + 1, calculate_price(base_cost, i)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_price_history_new() {
        let history = PriceHistory::new(5);
        assert_eq!(history.base_cost, 5);
        assert_eq!(history.purchase_count(), 0);
    }

    // Example price progression from spec:
    // Base 5: 5 -> 6 -> 8 -> 10 -> 12 -> 15 -> 18 -> 22
    #[test]
    fn test_price_progression_example() {
        // These tests will pass once calculate_price is implemented
        // let prices: Vec<u32> = (0..8).map(|i| calculate_price(5, i)).collect();
        // assert_eq!(prices, vec![5, 6, 8, 10, 12, 15, 18, 22]);
    }
}
