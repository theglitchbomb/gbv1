//! MatrixDisarrayWarning Component
//!
//! Warning dialog for matrix disarray (level 3+ danger)

use dioxus::prelude::*;

/// MatrixDisarrayWarning component - warning dialog
#[component]
pub fn MatrixDisarrayWarning(
    /// Player's current points for cash out display
    player_points: u32,
    /// Handler for accepting disarray
    on_accept: EventHandler<()>,
    /// Handler for caching out
    on_cache_out: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "warning-panel",
            // Header
            div { class: "panel-header",
                div { class: "panel-title warning", " MATRIX DISARRAY " }
                div { class: "panel-subtitle warning", "SYSTEM OVERLOAD DETECTED" }
            }
            
            // Content
            div { class: "panel-content",
                // Warning message box
                div { class: "panel-message-box warning",
                    div { class: "panel-message",
                        div { class: "panel-message-line",
                            span { class: "panel-message-label warning", "WARNING: " }
                            span { class: "panel-message-text warning", 
                                "Proceeding beyond Level 3 will destabilize the quantum matrix."
                            }
                        }
                        div { class: "panel-message-line",
                            span { class: "panel-message-text warning", "Consequence: An additional " }
                            span { class: "panel-message-highlight warning", "2-DAMAGE BOMB ORB" }
                            span { class: "panel-message-text warning", " will be injected into your glitch rift." }
                        }
                        div { class: "panel-message-line",
                            span { class: "panel-message-note warning",
                                "This bomb will persist through Levels 4 through 7. Continue at your own risk."
                            }
                        }
                    }
                }
                
                // Action buttons
                div { class: "panel-buttons",
                    button {
                        class: "panel-btn cancel",
                        onclick: move |_| on_cache_out.call(()),
                        div { class: "panel-btn-label", "CACHE OUT" }
                        div { class: "panel-btn-subtitle", "(+{player_points})" }
                    }
                    
                    button {
                        class: "panel-btn accept",
                        onclick: move |_| on_accept.call(()),
                        div { class: "panel-btn-label", "ACCEPT DISARRAY" }
                        div { class: "panel-btn-subtitle", "CONTINUE PLAY" }
                    }
                }
                
                // Footer
                div { class: "panel-footer warning", "[LEVEL_3_MATRIX_BREACH_PROTOCOL]" }
            }
        }
    }
}
