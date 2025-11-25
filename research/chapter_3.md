# Chapter 3: Orb System

## Overview

The orb system is the core gameplay mechanic of Glitch Bomb. Players draw orbs from a bag, and each orb type produces different effects. The system is implemented across two files:
- `src/orb/mod.rs` - Orb types, bag mechanics, and tracking
- `src/orb/effects.rs` - Effect calculations and application

## Orb Types

**Location**: `src/orb/mod.rs:17-87`

```rust
pub enum Orb {
    Bomb(u8),              // Deals damage
    Point(u8),             // Grants points (affected by multiplier)
    Health(u8),            // Restores health
    Multiplier(f64),       // Increases point multiplier
    PointsPerAnyOrb(u8),   // Points based on remaining orbs
    PointsPerBombPulled(u8), // Points based on bombs consumed
    GlitchChips(u32),      // Grants chips directly
    MoonRocks(u32),        // Grants MoonRocks directly
}
```

### Orb Type Details

| Orb Type | Value Meaning | Multiplier Affected | Notes |
|----------|---------------|---------------------|-------|
| `Bomb(damage)` | Damage amount | No | Reduces health, can kill |
| `Point(base)` | Base point value | **Yes** | Most common point source |
| `Health(heal)` | Heal amount | No | Caps at max health (5) |
| `Multiplier(increase)` | Additive increase | No | Stacks additively |
| `PointsPerAnyOrb(value)` | Points per remaining orb | **Yes** | Formula: `remaining * value * mult` |
| `PointsPerBombPulled(value)` | Points per bomb consumed | **Yes** | Formula: `consumed * value * mult` |
| `GlitchChips(amount)` | Chip amount | No | Direct currency gain |
| `MoonRocks(amount)` | MR amount | No | Direct currency gain |

### Type Checks

```rust
impl Orb {
    pub const fn is_bomb(&self) -> bool;
    pub const fn is_point_generating(&self) -> bool;      // Point, PointsPerAnyOrb, PointsPerBombPulled
    pub const fn is_multiplier_affected(&self) -> bool;   // Same as point_generating
    pub const fn type_name(&self) -> &'static str;
}
```

## Orb Instance and Identity

**Location**: `src/orb/mod.rs:92-122`

Each orb in the bag has a unique identity:

```rust
pub struct OrbId(pub u64);

pub struct OrbInstance {
    pub id: OrbId,
    pub orb: Orb,
}
```

This allows tracking specific orbs across operations (e.g., knowing which exact bomb killed the player).

## Orb Bag

**Location**: `src/orb/mod.rs:132-258`

The `OrbBag` is the collection of orbs available to draw:

```rust
pub struct OrbBag {
    orbs: Vec<OrbInstance>,
    next_id: u64,
}
```

### Key Operations

| Method | Description |
|--------|-------------|
| `new()` | Create empty bag |
| `starting_bag()` | Create standard starting bag (11 orbs) |
| `from_orbs(orbs)` | Create from orb list |
| `len()` / `is_empty()` | Size queries |
| `add(orb)` | Add single orb, returns OrbId |
| `add_many(orbs)` | Add multiple orbs |
| `draw_random()` | Draw and remove random orb |
| `draw_by_id(id)` | Draw specific orb by ID |
| `peek_all()` | View all orbs without removing |
| `count_by_type(predicate)` | Count orbs matching predicate |
| `count_bombs()` | Count bomb orbs |
| `total_bomb_damage()` | Sum of all bomb damage values |

### Random Drawing

```rust
pub fn draw_random(&mut self) -> Option<OrbInstance> {
    if self.orbs.is_empty() {
        return None;
    }
    // Uses hash-based pseudo-random selection
    let index = (hash as usize) % self.orbs.len();
    Some(self.orbs.remove(index))
}
```

Note: The current implementation uses a simple hash-based approach. A production game would use a proper RNG.

## Starting Bag Composition

**Location**: `src/orb/mod.rs:341-370`, `src/config.rs:52-73`

The starting bag contains 11 orbs:

| Orb Type | Count | Values |
|----------|-------|--------|
| Bomb | 4 | 1, 1, 2, 3 (total 7 damage) |
| Point | 3 | 5, 5, 5 (total 15 base points) |
| Health | 1 | 1 |
| Multiplier | 1 | 1.0x (doubles multiplier) |
| PointsPerAnyOrb | 1 | 1 |
| PointsPerBombPulled | 1 | 4 |

```rust
pub fn starting_orbs() -> Vec<Orb> {
    let mut orbs = Vec::with_capacity(STARTING_BAG_SIZE);
    for &damage in &STARTING_BOMB_VALUES { orbs.push(Orb::Bomb(damage)); }
    for &points in &STARTING_POINT_VALUES { orbs.push(Orb::Point(points)); }
    orbs.push(Orb::Health(STARTING_HEALTH_VALUE));
    orbs.push(Orb::Multiplier(STARTING_MULTIPLIER_VALUE));
    orbs.push(Orb::PointsPerAnyOrb(STARTING_POINTS_PER_ANY_ORB_VALUE));
    orbs.push(Orb::PointsPerBombPulled(STARTING_POINTS_PER_BOMB_PULLED_VALUE));
    orbs
}
```

## Purchased Orbs Tracking

**Location**: `src/orb/mod.rs:265-309`

Tracks orbs purchased from the shop during a round:

```rust
pub struct PurchasedOrbs {
    orbs: Vec<Orb>,
}
```

### Key Operations

| Method | Description |
|--------|-------------|
| `new()` | Create empty tracker |
| `add(orb)` | Add purchased orb |
| `add_many(orbs)` | Add multiple orbs |
| `all()` | Get all purchased orbs |
| `count()` | Count of purchases |
| `build_bag()` | Create bag with starting orbs + purchases |
| `clear()` | Reset for new round |

The `build_bag()` method is key - it reconstructs the bag for each level:
```rust
pub fn build_bag(&self) -> OrbBag {
    let mut bag = OrbBag::starting_bag();
    bag.add_many(self.orbs.iter().cloned());
    bag
}
```

## Draw Context

**Location**: `src/orb/mod.rs:316-335`

Context needed to calculate orb effects:

```rust
pub struct DrawContext {
    pub multiplier: Multiplier,      // Current multiplier value
    pub orbs_remaining: usize,       // Orbs left after this draw
    pub bombs_consumed: u32,         // Bombs consumed this level
}
```

This is passed to effect calculations for orbs like `PointsPerAnyOrb` and `PointsPerBombPulled`.

## Orb Effects

**Location**: `src/orb/effects.rs`

### OrbEffect Enum

```rust
pub enum OrbEffect {
    Damage { amount: u8, is_lethal: bool },
    PointsEarned { base_points: u32, multiplier_used: Multiplier, final_points: u32 },
    HealthRestored { amount: u8, actual_healed: u8, new_health: Health },
    MultiplierIncreased { increase: f64, new_multiplier: Multiplier },
    ChipsEarned { amount: u32 },
    MoonRocksEarned { amount: u32 },
}
```

### Effect Calculation

**Location**: `src/orb/effects.rs:61-76`

```rust
pub fn calculate_effect(orb: &Orb, context: &DrawContext, current_health: Health) -> OrbEffect
```

This pure function calculates what effect an orb would have given the current context.

**Calculation Examples**:

1. **Bomb**: `OrbEffect::Damage { amount, is_lethal: new_health.is_dead() }`

2. **Point(5)** with 2.0x multiplier:
   ```rust
   final_points = multiplier.apply(5) // = floor(5 * 2.0) = 10
   ```

3. **PointsPerAnyOrb(2)** with 10 remaining, 1.5x multiplier:
   ```rust
   base_points = 10 * 2 // = 20
   final_points = floor(20 * 1.5) // = 30
   ```

4. **PointsPerBombPulled(4)** with 3 bombs consumed, 2.0x multiplier:
   ```rust
   base_points = 3 * 4 // = 12
   final_points = floor(12 * 2.0) // = 24
   ```

### Draw Result

**Location**: `src/orb/effects.rs:165-211`

Aggregated changes from a draw:

```rust
pub struct DrawResult {
    pub orb_drawn: Option<OrbInstance>,
    pub points_delta: u32,
    pub health_delta: i8,           // Negative for damage
    pub multiplier_delta: f64,
    pub chips_delta: u32,
    pub moon_rocks_delta: u32,
    pub is_lethal: bool,
    pub bomb_consumed: bool,
    pub effect_detail: Option<OrbEffect>,
}
```

### Applying Draw Results

**Location**: `src/orb/effects.rs:226-261`

```rust
pub fn apply_draw_result(
    result: &DrawResult,
    current_points: Points,
    current_health: Health,
    current_multiplier: Multiplier,
    current_chips: GlitchChips,
    current_moon_rocks: MoonRocks,
) -> AppliedDrawResult
```

Returns:
```rust
pub struct AppliedDrawResult {
    pub new_points: Points,
    pub new_health: Health,
    pub new_multiplier: Multiplier,
    pub new_chips: GlitchChips,
    pub new_moon_rocks: MoonRocks,
    pub is_dead: bool,
}
```

## Preview and Analysis Functions

**Location**: `src/orb/effects.rs:269-347`

For AI/strategy purposes:

```rust
// Preview a draw without modifying state
pub fn preview_draw(orb: &Orb, context: &DrawContext, current_health: Health) -> OrbEffect

// Calculate expected points from entire bag (simplified)
pub fn calculate_bag_expected_value(
    bag: &OrbBag,
    initial_multiplier: Multiplier,
    initial_health: Health,
) -> f64

// Calculate survival probability given bag contents
pub fn calculate_survival_probability(
    bag: &OrbBag,
    current_health: Health,
) -> f64
```

## Bag Validation

**Location**: `src/orb/mod.rs:372-407`

```rust
pub fn validate_bag(bag: &OrbBag) -> Result<(), BagValidationError>
```

Validates:
- Bomb damage > 0
- Point value > 0
- Multiplier > 0

## Orb System Flow

```
┌─────────────────────────────────────────────────────────┐
│                    ROUND START                          │
│  PurchasedOrbs::new() - empty tracker                   │
└────────────────────────┬────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────┐
│                    LEVEL START                          │
│  bag = purchased_orbs.build_bag()                       │
│  (starting 11 + any purchases)                          │
└────────────────────────┬────────────────────────────────┘
                         │
                   ┌─────▼─────┐
                   │ Draw Loop │◄────────────────┐
                   └─────┬─────┘                 │
                         │                       │
            ┌────────────▼────────────┐          │
            │ orb = bag.draw_random() │          │
            └────────────┬────────────┘          │
                         │                       │
            ┌────────────▼────────────┐          │
            │ effect = calculate_     │          │
            │   effect(orb, context)  │          │
            └────────────┬────────────┘          │
                         │                       │
            ┌────────────▼────────────┐          │
            │ applied = apply_draw_   │          │
            │   result(...)           │          │
            └────────────┬────────────┘          │
                         │                       │
                   Check outcomes:               │
                   - Dead? → End round           │
                   - Milestone? → Decision       │
                   - Bag empty? → End round      │
                   - Otherwise → Continue────────┘
                         │
                    (if continue)
                         │
┌────────────────────────▼────────────────────────────────┐
│                      SHOPPING                           │
│  purchased_orbs.add(shop_orb)                           │
└────────────────────────┬────────────────────────────────┘
                         │
                    Next Level
                    (rebuild bag)
```

## Integration Points

1. **Level State Machine** (`src/level/actions.rs:196-343`)
   - Calls `bag.draw_random()` on `DrawOrb` action
   - Creates `DrawContext` from current level state
   - Calls `calculate_effect()` and `apply_draw_result()`
   - Updates `DrawingState` with new values

2. **Round State Machine** (`src/round/state.rs:426-433`)
   - Maintains `PurchasedOrbs` across levels
   - Passes purchased orbs to level initialization

3. **Shop System** (`src/shop/mod.rs`)
   - Shop items define which `Orb` is granted on purchase
   - Round state tracks purchases in `PurchasedOrbs`
