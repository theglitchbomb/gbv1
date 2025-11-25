//! CashOutConfirmation Component
//!
//! Confirmation dialog for cashing out

use dioxus::prelude::*;

/// Cash out phase
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum CashOutPhase {
    #[default]
    Level,
    Marketplace,
    Confirmation,
}

/// CashOutConfirmation component - confirmation dialog
#[component]
pub fn CashOutConfirmation(
    /// Current points to convert
    points: u32,
    /// Current phase
    #[props(default)]
    phase: CashOutPhase,
    /// Handler for confirm
    on_confirm: EventHandler<()>,
    /// Handler for cancel
    on_cancel: EventHandler<()>,
) -> Element {
    let warning_message = match phase {
        CashOutPhase::Level => "You'll lose progress and moonrocks.",
        CashOutPhase::Marketplace | CashOutPhase::Confirmation => "This will end your run.",
    };

    rsx! {
        div { class: "confirmation-panel",
            // Header
            div { class: "panel-header",
                div { class: "panel-title confirmation", " CASH OUT CONFIRMATION " }
                div { class: "panel-subtitle confirmation", "CONVERT POINTS TO MOONROCKS" }
            }
            
            // Content
            div { class: "panel-content",
                // Confirmation message box
                div { class: "panel-message-box confirmation",
                    div { class: "panel-message",
                        div { class: "panel-message-line",
                            span { class: "panel-message-label confirmation", "CONFIRM: " }
                            span { class: "panel-message-text confirmation", "Cash out " }
                            span { class: "panel-message-highlight confirmation", "{points} points" }
                            span { class: "panel-message-text confirmation", " for " }
                            span { class: "panel-message-highlight confirmation", "{points} moonrocks" }
                            span { class: "panel-message-text confirmation", "?" }
                        }
                        div { class: "panel-message-line",
                            span { class: "panel-message-note confirmation", "{warning_message}" }
                        }
                    }
                }
                
                // Action buttons
                div { class: "panel-buttons",
                    button {
                        class: "panel-btn cancel",
                        onclick: move |_| on_cancel.call(()),
                        div { class: "panel-btn-label", "CANCEL" }
                        div { class: "panel-btn-subtitle", "CONTINUE PLAYING" }
                    }
                    
                    button {
                        class: "panel-btn confirm",
                        onclick: move |_| on_confirm.call(()),
                        div { class: "panel-btn-label", "CONFIRM CACHE OUT" }
                        div { class: "panel-btn-subtitle", "(+{points})" }
                    }
                }
                
                // Footer
                div { class: "panel-footer confirmation", "[POINTS_CONVERSION_PROTOCOL]" }
            }
        }
    }
}
