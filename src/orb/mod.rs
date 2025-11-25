//! Orb types, bag mechanics, and orb effects.
//!
//! Orbs are the core gameplay mechanic. Players draw orbs from a bag,
//! and each orb type has different effects on the game state.

pub mod effects;

use crate::currency::{GlitchChips, Health, MoonRocks, Multiplier, Points};

// =============================================================================
// ORB TYPES
// =============================================================================

/// The 8 types of orbs in the game.
///
/// Each orb has a type and a value that determines its effect magnitude.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Orb {
    /// Deals damage to the player
    /// Value = damage amount
    Bomb(u8),

    /// Grants points (affected by multiplier)
    /// Value = base point amount
    Point(u8),

    /// Restores health (capped at max)
    /// Value = heal amount
    Health(u8),

    /// Increases the point multiplier (additive)
    /// Value = multiplier increase
    Multiplier(f64),

    /// Grants points based on orbs remaining in bag
    /// Formula: orbs_remaining * value * multiplier
    PointsPerAnyOrb(u8),

    /// Grants points based on bombs already consumed this level
    /// Formula: bombs_consumed * value * multiplier
    PointsPerBombPulled(u8),

    /// Grants Glitch Chips directly (not affected by multiplier)
    /// Value = chip amount
    GlitchChips(u32),

    /// Grants Moon Rocks directly (not affected by multiplier)
    /// Value = moon rock amount
    MoonRocks(u32),
}

impl Orb {
    /// Check if this orb is a bomb
    pub const fn is_bomb(&self) -> bool {
        matches!(self, Orb::Bomb(_))
    }

    /// Check if this orb grants points (directly or indirectly)
    pub const fn is_point_generating(&self) -> bool {
        matches!(
            self,
            Orb::Point(_) | Orb::PointsPerAnyOrb(_) | Orb::PointsPerBombPulled(_)
        )
    }

    /// Check if this orb is affected by the multiplier
    pub const fn is_multiplier_affected(&self) -> bool {
        matches!(
            self,
            Orb::Point(_) | Orb::PointsPerAnyOrb(_) | Orb::PointsPerBombPulled(_)
        )
    }

    /// Get a display name for this orb type
    pub const fn type_name(&self) -> &'static str {
        match self {
            Orb::Bomb(_) => "Bomb",
            Orb::Point(_) => "Point",
            Orb::Health(_) => "Health",
            Orb::Multiplier(_) => "Multiplier",
            Orb::PointsPerAnyOrb(_) => "Points Per Any Orb",
            Orb::PointsPerBombPulled(_) => "Points Per Bomb Pulled",
            Orb::GlitchChips(_) => "Glitch Chips",
            Orb::MoonRocks(_) => "Moon Rocks",
        }
    }
}

// =============================================================================
// ORB ID - Unique identifier for orb instances
// =============================================================================

/// Unique identifier for an orb instance in the bag.
/// Used to track specific orbs across operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrbId(pub u64);

impl OrbId {
    /// Create a new OrbId
    pub const fn new(id: u64) -> Self {
        Self(id)
    }
}

// =============================================================================
// ORB INSTANCE - Orb with unique ID
// =============================================================================

/// An orb instance with a unique identifier.
/// This allows tracking specific orbs in the bag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbInstance {
    pub id: OrbId,
    pub orb: Orb,
}

impl OrbInstance {
    /// Create a new orb instance
    pub const fn new(id: OrbId, orb: Orb) -> Self {
        Self { id, orb }
    }
}

// =============================================================================
// ORB BAG - Collection of orbs to draw from
// =============================================================================

/// The orb bag contains all orbs available to draw.
///
/// - Orbs are drawn randomly and removed from the bag
/// - At the start of each level, bag resets to base + accumulated shop purchases
/// - At the start of each round, bag resets to base only
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrbBag {
    /// All orbs currently in the bag
    orbs: Vec<OrbInstance>,
    /// Counter for generating unique orb IDs
    next_id: u64,
}

impl OrbBag {
    /// Create an empty orb bag
    pub fn new() -> Self {
        Self {
            orbs: Vec::new(),
            next_id: 0,
        }
    }

    /// Create the starting bag for a new round
    pub fn starting_bag() -> Self {
        Self::from_orbs(starting_orbs())
    }

    /// Create a bag from a list of orbs
    pub fn from_orbs(orbs: impl IntoIterator<Item = Orb>) -> Self {
        let mut bag = Self::new();
        bag.add_many(orbs);
        bag
    }

    /// Get the number of orbs in the bag
    pub fn len(&self) -> usize {
        self.orbs.len()
    }

    /// Check if the bag is empty
    pub fn is_empty(&self) -> bool {
        self.orbs.is_empty()
    }

    /// Add an orb to the bag
    pub fn add(&mut self, orb: Orb) -> OrbId {
        let id = self.next_orb_id();
        self.orbs.push(OrbInstance::new(id, orb));
        id
    }

    /// Add multiple orbs to the bag
    pub fn add_many(&mut self, orbs: impl IntoIterator<Item = Orb>) {
        for orb in orbs {
            self.add(orb);
        }
    }

    /// Draw a random orb from the bag (removes it)
    /// Returns None if the bag is empty
    pub fn draw_random(&mut self) -> Option<OrbInstance> {
        if self.orbs.is_empty() {
            return None;
        }
        // Use simple random index selection
        // In a real implementation, you'd use a proper RNG
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        use std::time::{SystemTime, UNIX_EPOCH};
        
        let mut hasher = DefaultHasher::new();
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        seed.hash(&mut hasher);
        self.next_id.hash(&mut hasher);
        let hash = hasher.finish();
        
        let index = (hash as usize) % self.orbs.len();
        Some(self.orbs.remove(index))
    }

    /// Draw a specific orb by ID (removes it)
    /// Returns None if the orb is not found
    pub fn draw_by_id(&mut self, id: OrbId) -> Option<OrbInstance> {
        let index = self.orbs.iter().position(|o| o.id == id)?;
        Some(self.orbs.remove(index))
    }

    /// Peek at all orbs without removing them
    pub fn peek_all(&self) -> &[OrbInstance] {
        &self.orbs
    }

    /// Count orbs of a specific type
    pub fn count_by_type<F>(&self, predicate: F) -> usize
    where
        F: Fn(&Orb) -> bool,
    {
        self.orbs.iter().filter(|o| predicate(&o.orb)).count()
    }

    /// Count the number of bomb orbs in the bag
    pub fn count_bombs(&self) -> usize {
        self.count_by_type(|o| o.is_bomb())
    }

    /// Get total damage from all bombs in bag
    pub fn total_bomb_damage(&self) -> u32 {
        self.orbs
            .iter()
            .filter_map(|o| match o.orb {
                Orb::Bomb(damage) => Some(damage as u32),
                _ => None,
            })
            .sum()
    }

    /// Clone the bag state (for preview/simulation)
    pub fn clone_state(&self) -> Self {
        self.clone()
    }

    /// Generate the next unique orb ID
    fn next_orb_id(&mut self) -> OrbId {
        let id = OrbId::new(self.next_id);
        self.next_id += 1;
        id
    }
}

// =============================================================================
// PURCHASED ORBS TRACKING
// =============================================================================

/// Tracks orbs purchased from the shop during a round.
/// These accumulate across levels and are used to reconstruct the bag.
#[derive(Debug, Clone, Default)]
pub struct PurchasedOrbs {
    /// List of all orbs purchased this round
    orbs: Vec<Orb>,
}

impl PurchasedOrbs {
    /// Create a new empty purchased orbs tracker
    pub fn new() -> Self {
        Self { orbs: Vec::new() }
    }

    /// Add a purchased orb
    pub fn add(&mut self, orb: Orb) {
        self.orbs.push(orb);
    }

    /// Add multiple purchased orbs
    pub fn add_many(&mut self, orbs: impl IntoIterator<Item = Orb>) {
        self.orbs.extend(orbs);
    }

    /// Get all purchased orbs
    pub fn all(&self) -> &[Orb] {
        &self.orbs
    }

    /// Get the count of purchased orbs
    pub fn count(&self) -> usize {
        self.orbs.len()
    }

    /// Create an orb bag with starting orbs + all purchased orbs
    pub fn build_bag(&self) -> OrbBag {
        let mut bag = OrbBag::starting_bag();
        bag.add_many(self.orbs.iter().cloned());
        bag
    }

    /// Clear all purchased orbs (for new round)
    pub fn clear(&mut self) {
        self.orbs.clear();
    }
}

// =============================================================================
// DRAW CONTEXT - Information needed to calculate orb effects
// =============================================================================

/// Context required to calculate the effect of drawing an orb.
#[derive(Debug, Clone, Copy)]
pub struct DrawContext {
    /// Current multiplier
    pub multiplier: Multiplier,
    /// Number of orbs remaining in bag (after this draw)
    pub orbs_remaining: usize,
    /// Number of bombs consumed this level (before this draw)
    pub bombs_consumed: u32,
}

impl DrawContext {
    /// Create a new draw context
    pub const fn new(multiplier: Multiplier, orbs_remaining: usize, bombs_consumed: u32) -> Self {
        Self {
            multiplier,
            orbs_remaining,
            bombs_consumed,
        }
    }
}

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

/// Create the list of starting orbs for a new round
pub fn starting_orbs() -> Vec<Orb> {
    use crate::config::*;
    
    let mut orbs = Vec::with_capacity(STARTING_BAG_SIZE);
    
    // Add bombs: 4 bombs with values [1, 1, 2, 3]
    for &damage in &STARTING_BOMB_VALUES {
        orbs.push(Orb::Bomb(damage));
    }
    
    // Add point orbs: 3 orbs with value 5 each
    for &points in &STARTING_POINT_VALUES {
        orbs.push(Orb::Point(points));
    }
    
    // Add 1 health orb with value 1
    orbs.push(Orb::Health(STARTING_HEALTH_VALUE));
    
    // Add 1 multiplier orb with value 1.0
    orbs.push(Orb::Multiplier(STARTING_MULTIPLIER_VALUE));
    
    // Add 1 points-per-any-orb with value 1
    orbs.push(Orb::PointsPerAnyOrb(STARTING_POINTS_PER_ANY_ORB_VALUE));
    
    // Add 1 points-per-bomb-pulled with value 4
    orbs.push(Orb::PointsPerBombPulled(STARTING_POINTS_PER_BOMB_PULLED_VALUE));
    
    orbs
}

/// Validate that an orb bag is in a legal state
pub fn validate_bag(bag: &OrbBag) -> Result<(), BagValidationError> {
    // Check each orb for valid values
    for orb_instance in bag.peek_all() {
        match orb_instance.orb {
            Orb::Bomb(0) => {
                return Err(BagValidationError::InvalidOrbValue(
                    "Bomb damage cannot be 0".to_string(),
                ));
            }
            Orb::Point(0) => {
                return Err(BagValidationError::InvalidOrbValue(
                    "Point value cannot be 0".to_string(),
                ));
            }
            Orb::Multiplier(m) if m <= 0.0 => {
                return Err(BagValidationError::InvalidOrbValue(
                    "Multiplier must be positive".to_string(),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Error type for bag validation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BagValidationError {
    /// Bag is empty when it shouldn't be
    EmptyBag,
    /// Bag contains invalid orb values
    InvalidOrbValue(String),
    /// Other validation error
    Other(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_orb_type_checks() {
        assert!(Orb::Bomb(1).is_bomb());
        assert!(!Orb::Point(5).is_bomb());

        assert!(Orb::Point(5).is_point_generating());
        assert!(Orb::PointsPerAnyOrb(1).is_point_generating());
        assert!(!Orb::Bomb(1).is_point_generating());
        assert!(!Orb::GlitchChips(10).is_point_generating());
    }
}
