//! ChipIcon Component
//!
//! SVG chip/currency icon component matching the Svelte ChipIcon.svelte

use dioxus::prelude::*;

/// Size variants for the ChipIcon
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ChipIconSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ChipIconSize {
    /// Get the CSS class for this size
    pub fn class(&self) -> &'static str {
        match self {
            ChipIconSize::Sm => "chip-icon sm",
            ChipIconSize::Md => "chip-icon md",
            ChipIconSize::Lg => "chip-icon lg",
        }
    }
}

/// ChipIcon component - displays a chip/currency SVG icon
#[component]
pub fn ChipIcon(
    /// Size of the icon (sm, md, lg)
    #[props(default)]
    size: ChipIconSize,
    /// Additional CSS class
    #[props(default)]
    class: String,
) -> Element {
    let size_class = size.class();
    let full_class = if class.is_empty() {
        size_class.to_string()
    } else {
        format!("{} {}", size_class, class)
    };

    rsx! {
        svg {
            class: "{full_class}",
            view_box: "0 0 24 24",
            fill: "none",
            xmlns: "http://www.w3.org/2000/svg",
            
            // Outer rectangle
            rect {
                x: "3.38",
                y: "3.38",
                width: "17.25",
                height: "17.25",
                rx: "2.18",
                stroke: "currentColor",
                stroke_width: "1.92",
                fill: "none",
            }
            
            // Inner rectangle
            rect {
                x: "7.21",
                y: "7.21",
                width: "9.58",
                height: "9.58",
                rx: "1.92",
                stroke: "currentColor",
                stroke_width: "1.92",
                fill: "none",
            }
            
            // Top pins
            line { x1: "7.21", y1: "0.5", x2: "7.21", y2: "2.42", stroke: "currentColor", stroke_width: "1.92" }
            line { x1: "12", y1: "0.5", x2: "12", y2: "2.42", stroke: "currentColor", stroke_width: "1.92" }
            line { x1: "16.79", y1: "0.5", x2: "16.79", y2: "2.42", stroke: "currentColor", stroke_width: "1.92" }
            
            // Bottom pins
            line { x1: "7.21", y1: "21.58", x2: "7.21", y2: "23.5", stroke: "currentColor", stroke_width: "1.92" }
            line { x1: "12", y1: "21.58", x2: "12", y2: "23.5", stroke: "currentColor", stroke_width: "1.92" }
            line { x1: "16.79", y1: "21.58", x2: "16.79", y2: "23.5", stroke: "currentColor", stroke_width: "1.92" }
            
            // Left pins
            line { x1: "0.5", y1: "16.79", x2: "2.42", y2: "16.79", stroke: "currentColor", stroke_width: "1.92" }
            line { x1: "0.5", y1: "12", x2: "2.42", y2: "12", stroke: "currentColor", stroke_width: "1.92" }
            line { x1: "0.5", y1: "7.21", x2: "2.42", y2: "7.21", stroke: "currentColor", stroke_width: "1.92" }
            
            // Right pins
            line { x1: "21.58", y1: "16.79", x2: "23.5", y2: "16.79", stroke: "currentColor", stroke_width: "1.92" }
            line { x1: "21.58", y1: "12", x2: "23.5", y2: "12", stroke: "currentColor", stroke_width: "1.92" }
            line { x1: "21.58", y1: "7.21", x2: "23.5", y2: "7.21", stroke: "currentColor", stroke_width: "1.92" }
        }
    }
}
