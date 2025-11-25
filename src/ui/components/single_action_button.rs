//! SingleActionButton Component
//!
//! 3D-styled action button matching the Svelte SingleActionButton.svelte

use dioxus::prelude::*;

/// SingleActionButton component - 3D styled action button
#[component]
pub fn SingleActionButton(
    /// Button label text
    label: String,
    /// Click handler
    on_click: EventHandler<()>,
    /// Whether the button is enabled
    #[props(default = true)]
    is_enabled: bool,
    /// Whether the button has a glow effect
    #[props(default = false)]
    is_glowing: bool,
    /// Optional subtitle text
    #[props(default)]
    subtitle: Option<String>,
) -> Element {
    let button_class = if is_glowing {
        "button-3d glowing"
    } else {
        "button-3d"
    };

    rsx! {
        button {
            class: "{button_class}",
            disabled: !is_enabled,
            onclick: move |_| {
                if is_enabled {
                    on_click.call(());
                }
            },
            
            div { class: "button-content",
                div { class: "button-label", "{label}" }
                if let Some(sub) = &subtitle {
                    div { class: "button-subtitle", "{sub}" }
                }
            }
        }
    }
}

/// SingleActionButton with custom subtitle element
#[component]
pub fn SingleActionButtonWithSubtitle(
    /// Button label text
    label: String,
    /// Click handler
    on_click: EventHandler<()>,
    /// Whether the button is enabled
    #[props(default = true)]
    is_enabled: bool,
    /// Whether the button has a glow effect
    #[props(default = false)]
    is_glowing: bool,
    /// Custom subtitle element
    subtitle: Element,
) -> Element {
    let button_class = if is_glowing {
        "button-3d glowing"
    } else {
        "button-3d"
    };

    rsx! {
        button {
            class: "{button_class}",
            disabled: !is_enabled,
            onclick: move |_| {
                if is_enabled {
                    on_click.call(());
                }
            },
            
            div { class: "button-content",
                div { class: "button-label", "{label}" }
                {subtitle}
            }
        }
    }
}
