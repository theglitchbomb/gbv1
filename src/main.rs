//! Glitch Bomb - CLI Entry Point
//!
//! This is the main binary entry point.
//! The game logic is in the library crate.

use std::io;

fn main() -> io::Result<()> {
    glitch_bomb::ui::run()
}
