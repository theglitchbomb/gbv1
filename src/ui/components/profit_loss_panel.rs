//! ProfitLossPanel Component
//!
//! Displays profit/loss chart and current P/L status

use dioxus::prelude::*;

/// Point history entry for chart
#[derive(Debug, Clone, PartialEq)]
pub struct PointHistoryEntry {
    pub points: u32,
    pub cumulative_cost: u32,
    pub action: String,
}

/// ProfitLossPanel component - displays P/L chart
#[component]
pub fn ProfitLossPanel(
    /// Current points
    points: u32,
    /// Cumulative level cost
    cumulative_cost: u32,
    /// Point history for chart
    point_history: Vec<PointHistoryEntry>,
    /// Current level milestone
    milestone: u32,
) -> Element {
    let profit_loss = points as i32 - cumulative_cost as i32;
    
    let pnl_class = if profit_loss > 0 {
        "pnl-value positive"
    } else if profit_loss < 0 {
        "pnl-value negative"
    } else {
        "pnl-value neutral"
    };
    
    let pnl_display = if profit_loss >= 0 {
        format!("+{}", profit_loss)
    } else {
        format!("{}", profit_loss)
    };

    // Calculate chart data
    let chart_has_data = !point_history.is_empty();

    rsx! {
        div { class: "profit-loss-panel",
            // Header
            div { class: "pnl-header",
                div { class: "pnl-title", "P/L: {points}/{cumulative_cost}" }
                div { class: "{pnl_class}", "{pnl_display}" }
            }
            
            // Chart area
            div { class: "pnl-chart",
                if chart_has_data {
                    div { class: "pnl-chart-container",
                        ProfitLossChart {
                            point_history: point_history.clone(),
                            milestone: milestone,
                        }
                    }
                } else {
                    div { class: "pnl-empty", "No point data yet" }
                }
            }
        }
    }
}

/// Internal chart component
#[component]
fn ProfitLossChart(
    point_history: Vec<PointHistoryEntry>,
    milestone: u32,
) -> Element {
    if point_history.is_empty() {
        return rsx! { div { class: "pnl-empty", "No data" } };
    }

    // Calculate profit/loss values
    let pl_values: Vec<i32> = point_history
        .iter()
        .map(|h| h.points as i32 - h.cumulative_cost as i32)
        .collect();
    
    let max_pl = pl_values.iter().copied().max().unwrap_or(0);
    let min_pl = pl_values.iter().copied().min().unwrap_or(0);
    
    let max_value = max_pl.max(milestone as i32);
    let min_value = min_pl.min(-(point_history.last().map(|h| h.cumulative_cost).unwrap_or(0) as i32));
    let range = (max_value - min_value).max(1);
    
    // SVG dimensions
    let width = 250.0;
    let height = 170.0;
    
    // Build path segments
    let path_points: Vec<(f64, f64, bool)> = pl_values
        .iter()
        .enumerate()
        .map(|(i, &pl)| {
            let x = if pl_values.len() == 1 {
                width / 2.0
            } else {
                (i as f64 / (pl_values.len() - 1) as f64) * width
            };
            let y = height - ((pl - min_value) as f64 / range as f64) * height;
            let is_positive = pl >= 0;
            (x, y, is_positive)
        })
        .collect();
    
    // Build SVG path string
    let path_d = if path_points.is_empty() {
        String::new()
    } else {
        let mut d = format!("M {:.1},{:.1}", path_points[0].0, path_points[0].1);
        for (x, y, _) in path_points.iter().skip(1) {
            d.push_str(&format!(" L {:.1},{:.1}", x, y));
        }
        d
    };
    
    // Zero line Y position
    let zero_y = height - ((0 - min_value) as f64 / range as f64) * height;

    rsx! {
        svg {
            width: "100%",
            height: "100%",
            view_box: "0 0 300 220",
            preserve_aspect_ratio: "xMidYMid meet",
            
            // Grid pattern
            defs {
                pattern {
                    id: "grid",
                    width: "20",
                    height: "20",
                    pattern_units: "userSpaceOnUse",
                    path {
                        d: "M 20 0 L 0 0 0 20",
                        fill: "none",
                        stroke: "#4b5563",
                        stroke_width: "0.5",
                    }
                }
            }
            
            // Grid background
            rect {
                x: "25",
                y: "5",
                width: "250",
                height: "170",
                fill: "url(#grid)",
                opacity: "0.3",
            }
            
            // Chart area
            g {
                transform: "translate(25, 5)",
                
                // Zero line
                line {
                    x1: "0",
                    y1: "{zero_y:.1}",
                    x2: "250",
                    y2: "{zero_y:.1}",
                    stroke: "white",
                    stroke_width: "1",
                    stroke_dasharray: "2,2",
                }
                
                // Chart line
                path {
                    d: "{path_d}",
                    fill: "none",
                    stroke: "#10b981",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }
                
                // Data points
                for (i, (x, y, is_positive)) in path_points.iter().enumerate() {
                    circle {
                        key: "{i}",
                        cx: "{x:.1}",
                        cy: "{y:.1}",
                        r: "3",
                        fill: if *is_positive { "#10b981" } else { "#ef4444" },
                        stroke: "white",
                        stroke_width: "1",
                    }
                }
            }
            
            // Y-axis
            line {
                x1: "25",
                y1: "5",
                x2: "25",
                y2: "175",
                stroke: "white",
                stroke_width: "1",
            }
            
            // X-axis
            line {
                x1: "25",
                y1: "175",
                x2: "275",
                y2: "175",
                stroke: "white",
                stroke_width: "1",
            }
            
            // Y-axis labels
            text {
                x: "20",
                y: "10",
                fill: "white",
                font_size: "8",
                text_anchor: "end",
                "{max_value}"
            }
            text {
                x: "20",
                y: "180",
                fill: "white",
                font_size: "8",
                text_anchor: "end",
                "{min_value}"
            }
            text {
                x: "20",
                y: "{175.0 - zero_y + 3.0:.1}",
                fill: "white",
                font_size: "8",
                text_anchor: "end",
                font_weight: "bold",
                "0"
            }
            
            // X-axis labels
            text {
                x: "30",
                y: "190",
                fill: "white",
                font_size: "8",
                "Start"
            }
            text {
                x: "270",
                y: "190",
                fill: "white",
                font_size: "8",
                text_anchor: "end",
                if pl_values.len() > 1 {
                    "Exec {pl_values.len()}"
                } else {
                    "Current"
                }
            }
        }
    }
}
