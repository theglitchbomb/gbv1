//! TabViewSelector Component
//!
//! Tab navigation for switching between content panels

use dioxus::prelude::*;

/// Active tab variants
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ActiveTab {
    #[default]
    Profit,
    Probability,
    Log,
    Shop,
}

impl ActiveTab {
    pub fn label(&self) -> &'static str {
        match self {
            ActiveTab::Profit => "PROFIT",
            ActiveTab::Probability => "ODDS",
            ActiveTab::Log => "LOG",
            ActiveTab::Shop => "SHOP",
        }
    }
}

/// TabViewSelector component - tab navigation
#[component]
pub fn TabViewSelector(
    /// Current active tab
    active_tab: ActiveTab,
    /// Handler for tab change
    on_tab_change: EventHandler<ActiveTab>,
    /// Whether tabs are disabled
    #[props(default = false)]
    disabled: bool,
) -> Element {
    let tabs = [
        ActiveTab::Profit,
        ActiveTab::Probability,
        ActiveTab::Log,
        ActiveTab::Shop,
    ];

    rsx! {
        div { class: "tab-selector",
            for tab in tabs {
                {
                    let is_active = tab == active_tab;
                    let btn_class = if disabled {
                        "tab-btn disabled"
                    } else if is_active {
                        "tab-btn active"
                    } else {
                        "tab-btn"
                    };
                    
                    rsx! {
                        button {
                            class: "{btn_class}",
                            disabled: disabled,
                            onclick: move |_| {
                                if !disabled {
                                    on_tab_change.call(tab);
                                }
                            },
                            "{tab.label()}"
                        }
                    }
                }
            }
        }
    }
}
