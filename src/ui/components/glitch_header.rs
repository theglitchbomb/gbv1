//! GlitchHeader Component
//!
//! Header component with moonrocks display and control buttons

use dioxus::prelude::*;

/// Animation color state for moonrocks display
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum AnimationColor {
    #[default]
    Neutral,
    Increase,
    Decrease,
}

impl AnimationColor {
    pub fn class(&self) -> &'static str {
        match self {
            AnimationColor::Neutral => "neutral",
            AnimationColor::Increase => "increase",
            AnimationColor::Decrease => "decrease",
        }
    }
}

/// GlitchHeader component - displays moonrocks and control buttons
#[component]
pub fn GlitchHeader(
    /// Current moonrocks value
    moon_rocks: u32,
    /// Animation color state
    #[props(default)]
    animation_color: AnimationColor,
    /// Handler for skip to victory (easter egg)
    on_skip_to_victory: EventHandler<()>,
    /// Handler for reset
    on_reset: EventHandler<()>,
    /// Whether reset is enabled
    #[props(default = false)]
    can_reset: bool,
) -> Element {
    let color_class = animation_color.class();

    rsx! {
        div { class: "glitch-header",
            div { class: "glitch-header-grid",
                // Left: Skip button (disabled)
                div { class: "glitch-header-left",
                    button {
                        class: "header-btn skip",
                        disabled: true,
                        onclick: move |_| on_skip_to_victory.call(()),
                        title: "Skip to victory (for testing)",
                        "SKIP"
                    }
                }
                
                // Center: Moonrocks display
                div { class: "glitch-header-center",
                    div { class: "moon-rocks-display {color_class}",
                        "{moon_rocks}"
                        button {
                            class: "moon-rocks-btn",
                            onclick: move |_| {
                                // Easter egg click handler - would need state tracking
                            },
                            ""
                        }
                    }
                    div { class: "moon-rocks-label", "MOONROCKS" }
                }
                
                // Right: Reset button
                div { class: "glitch-header-right",
                    button {
                        class: "header-btn reset",
                        disabled: !can_reset,
                        onclick: move |_| {
                            if can_reset {
                                on_reset.call(());
                            }
                        },
                        "RESET"
                    }
                }
            }
        }
    }
}
