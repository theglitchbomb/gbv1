//! Glitch Bomb - CLI Entry Point
//!
//! This is the main binary entry point.
//! The game logic is in the library crate.

use glitch_bomb::GameState;

fn main() {
    println!("Glitch Bomb v{}", glitch_bomb::version());
    println!("====================");
    
    let state = GameState::new();
    println!("Starting Moon Rocks: {}", state.moon_rocks.value());
    println!("Game is ready to start!");
    
    // TODO: Implement game loop / UI
}
