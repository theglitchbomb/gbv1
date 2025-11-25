//! CSS Styles for Glitch Bomb UI
//!
//! These styles mirror the Svelte components' styling with a cyberpunk/terminal aesthetic.
//! Black backgrounds, white borders, monospace fonts, and minimal color palette.

/// Main CSS styles for the game UI
pub const GAME_STYLES: &str = r#"
/* ============================================================================= */
/* ROOT VARIABLES */
/* ============================================================================= */

:root {
    --bg-primary: #000000;
    --bg-secondary: #0a0a0a;
    --bg-card: #111111;
    --accent-primary: #ffffff;
    --accent-secondary: #cccccc;
    --text-primary: #ffffff;
    --text-secondary: #888888;
    --text-muted: #555555;
    --success: #10b981;
    --warning: #eab308;
    --danger: #ef4444;
    --info: #3b82f6;
    --purple: #8b5cf6;
    --chips-color: #facc15;
    --moonrocks-color: #a855f7;
    --health-color: #ef4444;
    --bomb-color: #f97316;
    --point-color: #22c55e;
    --mult-color: #3b82f6;
    --border-color: #ffffff;
    --border-muted: #333333;
}

/* ============================================================================= */
/* BASE STYLES */
/* ============================================================================= */

* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}

body {
    font-family: 'Courier New', 'Courier', monospace;
    background: var(--bg-primary);
    color: var(--text-primary);
    min-height: 100vh;
}

/* ============================================================================= */
/* GAME CONTAINER */
/* ============================================================================= */

.game-container {
    display: flex;
    flex-direction: column;
    padding: 0.25rem;
    gap: 0.25rem;
    height: 100vh;
    width: 100%;
    max-width: 100%;
    justify-content: space-between;
    overflow: hidden;
}

.game-container.shake {
    animation: shake 0.5s ease-in-out;
}

@keyframes shake {
    0%, 100% { transform: translateX(0); }
    10%, 30%, 50%, 70%, 90% { transform: translateX(-5px); }
    20%, 40%, 60%, 80% { transform: translateX(5px); }
}

/* ============================================================================= */
/* GLITCH HEADER */
/* ============================================================================= */

.glitch-header {
    padding: 0.25rem;
    border-radius: 0.5rem;
    border: 1px solid var(--border-color);
}

.glitch-header-grid {
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    align-items: center;
    gap: 0.25rem;
}

.glitch-header-left {
    display: flex;
    justify-content: flex-start;
}

.glitch-header-center {
    text-align: center;
}

.glitch-header-right {
    display: flex;
    justify-content: flex-end;
}

.moon-rocks-display {
    font-size: 1.5rem;
    font-weight: bold;
    margin: 0.125rem;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.25rem;
}

.moon-rocks-display.increase { color: var(--success); }
.moon-rocks-display.decrease { color: var(--danger); }
.moon-rocks-display.neutral { color: var(--text-primary); }

.moon-rocks-label {
    color: var(--text-primary);
    font-size: 0.625rem;
}

.moon-rocks-btn {
    text-align: center;
    cursor: pointer;
    background: none;
    border: none;
    font-size: 1.5rem;
}

.header-btn {
    padding: 0.75rem;
    font-size: 0.875rem;
    font-weight: 500;
    border-radius: 0.25rem;
    aspect-ratio: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 48px;
    transition: all 0.2s;
    background: transparent;
    cursor: pointer;
}

.header-btn.skip {
    color: var(--text-muted);
    border: 1px solid var(--text-muted);
    opacity: 0.5;
    cursor: not-allowed;
}

.header-btn.reset {
    color: var(--danger);
    border: 1px solid var(--danger);
}

.header-btn.reset:not(:disabled):hover {
    background: var(--danger);
    color: var(--bg-primary);
}

.header-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
}

/* ============================================================================= */
/* PLAYER STATS SECTION */
/* ============================================================================= */

.player-stats {
    padding: 0.5rem;
    border-radius: 0.5rem;
    border: 1px solid var(--border-color);
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
}

.player-stats-title {
    font-size: 1.25rem;
    font-weight: bold;
    color: var(--text-primary);
    text-align: center;
}

.player-stats-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 0.25rem;
    text-align: center;
}

.stat-item {
    display: flex;
    flex-direction: column;
    align-items: center;
}

.stat-value {
    font-size: 1.125rem;
    font-weight: bold;
}

.stat-value.chips { color: var(--chips-color); }
.stat-value.mult { color: var(--mult-color); }
.stat-value.level { color: var(--purple); }

.stat-label {
    color: var(--text-primary);
    font-size: 0.625rem;
}

.stat-value-row {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.125rem;
}

/* Progress Bars */
.progress-container {
    gap: 0.25rem;
    display: flex;
    flex-direction: column;
}

.progress-label {
    font-weight: bold;
    text-align: center;
    font-size: 0.75rem;
}

.progress-label.points { color: var(--success); }
.progress-label.health { color: var(--danger); }

.progress-bar {
    border-radius: 0.25rem;
    height: 1.5rem;
    border: 1px solid var(--border-color);
    overflow: hidden;
}

.progress-fill {
    background: var(--text-primary);
    height: 100%;
    border-radius: 0.25rem;
    transition: width 0.3s ease;
}

/* ============================================================================= */
/* TAB VIEW SELECTOR */
/* ============================================================================= */

.tab-selector {
    display: flex;
    justify-content: space-between;
    border-radius: 0.5rem;
    border: 1px solid var(--border-color);
    padding: 0.25rem;
    gap: 0.25rem;
}

.tab-btn {
    flex: 1;
    padding: 0.5rem;
    font-size: 0.75rem;
    font-weight: 500;
    transition: all 0.2s;
    border-radius: 0.25rem;
    border: none;
    cursor: pointer;
    background: transparent;
    color: var(--text-primary);
}

.tab-btn:hover:not(:disabled):not(.active) {
    background: var(--text-primary);
    color: var(--bg-primary);
}

.tab-btn.active {
    color: var(--bg-primary);
    background: var(--text-primary);
}

.tab-btn:disabled {
    color: var(--text-muted);
    border-color: var(--text-muted);
    cursor: not-allowed;
}

/* ============================================================================= */
/* ACTION BUTTONS */
/* ============================================================================= */

.action-buttons {
    display: flex;
    gap: 1rem;
    padding: 0.5rem;
    border-radius: 0.5rem;
    align-items: stretch;
}

/* 3D Button Styles */
.button-3d {
    width: 100%;
    min-height: 80px;
    padding: 0.25rem;
    border-radius: 0.25rem;
    font-size: 1.25rem;
    font-weight: 500;
    transition: all 0.15s ease;
    border: 2px solid var(--border-color);
    background: var(--bg-primary);
    color: var(--text-primary);
    cursor: pointer;
    
    box-shadow:
        0 -2px 0 0 rgba(255, 255, 255, 0.2) inset,
        0 2px 0 0 rgba(0, 0, 0, 0.3) inset,
        0 6px 0 0 rgba(80, 80, 80, 0.9),
        0 8px 16px -2px rgba(0, 0, 0, 0.7);
    transform: translateY(0);
}

.button-3d:not(:disabled):hover {
    background: var(--text-primary);
    color: var(--bg-primary);
    box-shadow:
        0 -2px 0 0 rgba(255, 255, 255, 0.3) inset,
        0 2px 0 0 rgba(0, 0, 0, 0.3) inset,
        0 8px 0 0 rgba(80, 80, 80, 1),
        0 10px 20px -2px rgba(0, 0, 0, 0.8);
    transform: translateY(-3px);
}

.button-3d:not(:disabled):active {
    box-shadow:
        0 2px 4px 0 rgba(0, 0, 0, 0.5) inset,
        0 1px 0 0 rgba(60, 60, 60, 0.6);
    transform: translateY(4px);
}

.button-3d:disabled {
    color: var(--text-muted);
    border-color: var(--text-muted);
    cursor: not-allowed;
    opacity: 0.6;
    box-shadow:
        0 2px 0 0 rgba(100, 100, 100, 0.1),
        0 3px 6px -2px rgba(0, 0, 0, 0.2);
}

.button-3d.glowing {
    box-shadow:
        0 -2px 0 0 rgba(255, 255, 255, 0.3) inset,
        0 2px 0 0 rgba(0, 0, 0, 0.3) inset,
        0 6px 0 0 rgba(80, 80, 80, 0.9),
        0 8px 24px 0 rgba(74, 222, 128, 0.6),
        0 0 40px rgba(74, 222, 128, 0.4);
}

.button-content {
    text-align: center;
    display: flex;
    flex-direction: column;
    justify-content: center;
    height: 100%;
}

.button-label {
    font-weight: 500;
}

.button-subtitle {
    font-size: 1rem;
    opacity: 0.75;
    margin-top: 0.125rem;
}

/* ============================================================================= */
/* CONTENT PANELS */
/* ============================================================================= */

.content-panel {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
}

/* Profit/Loss Panel */
.profit-loss-panel {
    padding: 0.5rem;
    border-radius: 0.5rem;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
    border: 1px solid var(--border-color);
    height: 100%;
    display: flex;
    flex-direction: column;
    min-height: 0;
}

.pnl-header {
    margin-bottom: 0.25rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
    flex-shrink: 0;
}

.pnl-title {
    font-size: 1rem;
    font-weight: bold;
    color: var(--text-primary);
}

.pnl-value {
    font-size: 1rem;
    font-weight: bold;
}

.pnl-value.positive { color: var(--success); }
.pnl-value.negative { color: var(--danger); }
.pnl-value.neutral { color: var(--text-primary); }

.pnl-chart {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow: hidden;
}

.pnl-chart-container {
    flex: 1;
    border-radius: 0.25rem;
    padding: 0.25rem;
    overflow: hidden;
    min-height: 0;
}

.pnl-empty {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    font-size: 0.75rem;
    min-height: 0;
}

/* Game Log Panel */
.game-log-panel {
    padding: 0.75rem;
    border-radius: 0.5rem;
    border: 1px solid var(--border-color);
    height: 100%;
    display: flex;
    flex-direction: column;
    min-height: 0;
}

.game-log-title {
    font-size: 1rem;
    font-weight: bold;
    margin-bottom: 0.75rem;
    color: var(--text-primary);
}

.game-log-entries {
    flex: 1;
    overflow-y: auto;
    min-height: 0;
}

.log-entry {
    display: flex;
    gap: 0.5rem;
    font-family: monospace;
    font-size: 0.875rem;
    margin-bottom: 0.125rem;
}

.log-timestamp {
    color: var(--text-secondary);
}

.log-content {
    flex: 1;
}

.log-empty {
    color: var(--text-muted);
    font-style: italic;
}

/* Log entry type colors */
.log-health { color: var(--danger); }
.log-points { color: var(--success); }
.log-bomb { color: var(--bomb-color); }
.log-multiplier { color: var(--mult-color); }
.log-chips { color: var(--chips-color); }
.log-moonrocks { color: var(--moonrocks-color); }
.log-system { color: var(--info); }
.log-warning { color: var(--warning); }
.log-error { color: var(--danger); }
.log-debug { color: var(--warning); }
.log-advance { color: var(--purple); }
.log-victory { color: var(--purple); }

/* Orb Bag Section */
.orb-bag-section {
    padding: 0.75rem;
    border-radius: 0.5rem;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
    border: 1px solid var(--border-color);
    height: 100%;
    display: flex;
    flex-direction: column;
}

.orb-bag-section.inactive {
    opacity: 0.6;
    pointer-events: none;
}

.orb-bag-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 0.75rem;
}

.orb-bag-title {
    font-size: 1rem;
    font-weight: bold;
    color: var(--text-primary);
}

.orb-bag-hint {
    font-size: 0.75rem;
    color: var(--text-primary);
    font-family: monospace;
    min-height: 1rem;
}

.orb-bag-grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 0.5rem;
    font-size: 0.875rem;
    flex: 1;
    overflow-y: auto;
}

.orb-type-column {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
}

.orb-type-column.empty { opacity: 0.5; }

.orb-type-header {
    text-align: center;
    margin-bottom: 0.5rem;
}

.orb-type-icon {
    font-size: 1.25rem;
}

.orb-type-name {
    font-weight: 500;
    font-size: 0.875rem;
}

.orb-type-count {
    font-size: 0.875rem;
}

.orb-type-percent {
    font-size: 0.875rem;
}

.orb-type-name.bomb { color: var(--bomb-color); }
.orb-type-name.health { color: var(--danger); }
.orb-type-name.points { color: var(--success); }
.orb-type-name.mult { color: var(--mult-color); }
.orb-type-name.special { color: var(--chips-color); }

.orb-type-count.bomb { color: var(--bomb-color); }
.orb-type-count.health { color: var(--danger); }
.orb-type-count.points { color: var(--success); }
.orb-type-count.mult { color: var(--mult-color); }
.orb-type-count.special { color: var(--chips-color); }

.orb-type-percent.bomb { color: var(--bomb-color); }
.orb-type-percent.health { color: var(--danger); }
.orb-type-percent.points { color: var(--success); }
.orb-type-percent.mult { color: var(--mult-color); }
.orb-type-percent.special { color: var(--chips-color); }

.orb-items {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
}

.orb-item {
    min-width: 2rem;
    height: 2rem;
    padding: 0.25rem;
    border: 1px solid var(--border-color);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.875rem;
    font-weight: bold;
    transition: all 0.2s;
    cursor: pointer;
    background: transparent;
}

.orb-item:hover {
    background: var(--text-primary);
    color: var(--bg-primary);
}

.orb-item.consumed {
    border-color: var(--border-muted);
    background: var(--bg-secondary);
    color: var(--text-muted);
    cursor: default;
}

.orb-item.consumed:hover {
    background: var(--bg-secondary);
    color: var(--text-muted);
}

/* Marketplace View */
.marketplace-view {
    padding: 0.25rem;
    border-radius: 0.5rem;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
    border: 1px solid var(--border-color);
    height: 100%;
    display: flex;
    flex-direction: column;
}

.marketplace-view.closed {
    opacity: 0.6;
}

.marketplace-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 0.25rem;
}

.marketplace-title {
    font-size: 1rem;
    font-weight: bold;
    color: var(--text-primary);
}

.marketplace-balance {
    font-size: 1rem;
    font-weight: bold;
    color: var(--chips-color);
    display: flex;
    align-items: center;
    gap: 0.125rem;
}

.shop-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    grid-template-rows: repeat(2, 1fr);
    gap: 0.5rem;
    padding: 0.5rem;
    flex: 1;
}

.shop-item {
    position: relative;
    padding: 0.25rem;
    border-radius: 0.25rem;
    font-size: 0.75rem;
    font-weight: 500;
    transition: all 0.2s;
    min-height: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    background: transparent;
    cursor: pointer;
}

.shop-item.tier-common { border: 1px solid var(--text-secondary); }
.shop-item.tier-rare { border: 1px solid var(--mult-color); }
.shop-item.tier-cosmic { border: 1px solid var(--purple); }

.shop-item:not(:disabled):hover {
    background: var(--text-primary);
    color: var(--bg-primary);
}

.shop-item:disabled {
    background: var(--bg-secondary);
    color: var(--text-muted);
    cursor: not-allowed;
    opacity: 0.5;
}

.shop-item.glowing {
    background: var(--text-primary);
    border-color: var(--success);
    color: var(--bg-primary);
}

.shop-item-badge {
    position: absolute;
    bottom: 0.125rem;
    left: 0.125rem;
    font-size: 0.5rem;
    font-weight: bold;
    padding: 0.125rem 0.25rem;
    border-radius: 9999px;
    min-width: 1rem;
    text-align: center;
    z-index: 10;
    border: 1px solid var(--border-color);
    transition: all 0.2s;
}

.shop-item-content {
    height: 100%;
    width: 100%;
    display: flex;
    flex-direction: column;
}

.shop-item-placeholder {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
}

.shop-item-placeholder-icon {
    font-size: 1.5rem;
}

.shop-item-details {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
}

.shop-item-name {
    font-weight: bold;
    text-transform: uppercase;
    font-size: 0.625rem;
    line-height: 1.25;
    margin-bottom: 0.25rem;
}

.shop-item-orb-display {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 0.25rem;
}

.shop-item-orb-card {
    border: 2px solid;
    border-radius: 0.25rem;
    padding: 0.5rem 0.25rem;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 3rem;
    min-width: 3rem;
    transition: all 0.2s;
}

.shop-item-orb-card.points { border-color: var(--success); }
.shop-item-orb-card.mult { border-color: var(--mult-color); }
.shop-item-orb-card.health { border-color: var(--danger); }
.shop-item-orb-card.bomb { border-color: var(--bomb-color); }
.shop-item-orb-card.special { border-color: var(--chips-color); }

.shop-item-orb-icon {
    font-size: 1.125rem;
    margin-bottom: 0.125rem;
}

.shop-item-orb-text {
    font-size: 0.75rem;
    font-weight: bold;
}

.shop-item-orb-text.points { color: var(--success); }
.shop-item-orb-text.mult { color: var(--mult-color); }
.shop-item-orb-text.health { color: var(--danger); }
.shop-item-orb-text.bomb { color: var(--bomb-color); }
.shop-item-orb-text.special { color: var(--chips-color); }

.shop-item-price-section {
    display: flex;
    align-items: center;
    justify-content: space-between;
}

.shop-item-price {
    display: flex;
    align-items: center;
    gap: 0.125rem;
}

.shop-item-base-price {
    font-size: 0.625rem;
    opacity: 0.6;
    text-decoration: line-through;
}

.shop-item-current-price {
    font-size: 0.875rem;
    font-weight: bold;
}

.shop-item-closed {
    font-size: 0.75rem;
    opacity: 0.6;
}

/* ============================================================================= */
/* WARNING/CONFIRMATION MODALS */
/* ============================================================================= */

.warning-panel {
    padding: 0.5rem;
    border-radius: 0.5rem;
    border: 2px solid var(--danger);
    height: 100%;
    display: flex;
    flex-direction: column;
}

.confirmation-panel {
    padding: 0.5rem;
    border-radius: 0.5rem;
    border: 2px solid var(--warning);
    height: 100%;
    display: flex;
    flex-direction: column;
}

.panel-header {
    text-align: center;
    margin-bottom: 0.75rem;
}

.panel-title {
    font-weight: bold;
    letter-spacing: 0.05em;
}

.panel-title.warning { color: var(--danger); }
.panel-title.confirmation { color: var(--warning); }

.panel-subtitle {
    font-size: 0.75rem;
    font-family: monospace;
    letter-spacing: 0.05em;
}

.panel-subtitle.warning { color: var(--danger); opacity: 0.8; }
.panel-subtitle.confirmation { color: var(--warning); opacity: 0.8; }

.panel-content {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    gap: 1rem;
    max-width: 28rem;
    margin: 0 auto;
    width: 100%;
}

.panel-message-box {
    border-radius: 0.25rem;
    padding: 0.75rem;
    width: 100%;
}

.panel-message-box.warning {
    background: rgba(239, 68, 68, 0.1);
    border: 1px solid var(--danger);
}

.panel-message-box.confirmation {
    background: rgba(234, 179, 8, 0.1);
    border: 1px solid var(--warning);
}

.panel-message {
    font-family: monospace;
}

.panel-message-line {
    margin-bottom: 0.5rem;
}

.panel-message-line:last-child {
    margin-bottom: 0;
}

.panel-message-label {
    font-weight: bold;
}

.panel-message-label.warning { color: var(--danger); }
.panel-message-label.confirmation { color: var(--warning); }

.panel-message-text.warning { color: #fca5a5; }
.panel-message-text.confirmation { color: #fef08a; }

.panel-message-highlight {
    font-weight: bold;
}

.panel-message-highlight.warning { color: var(--danger); }
.panel-message-highlight.confirmation { color: #fef08a; }

.panel-message-note.warning {
    color: var(--danger);
    font-size: 0.75rem;
}

.panel-message-note.confirmation {
    color: #fef08a;
    font-size: 0.875rem;
}

.panel-buttons {
    display: flex;
    gap: 0.5rem;
    width: 100%;
}

.panel-btn {
    flex: 1;
    font-weight: bold;
    padding: 0.75rem 1rem;
    border-radius: 0.25rem;
    transition: all 0.2s;
    text-align: center;
    cursor: pointer;
}

.panel-btn.cancel {
    border: 2px solid var(--border-color);
    color: var(--text-primary);
    background: transparent;
}

.panel-btn.cancel:hover {
    background: var(--text-primary);
    color: var(--bg-primary);
}

.panel-btn.accept {
    border: 2px solid var(--danger);
    color: #fca5a5;
    background: rgba(127, 29, 29, 0.5);
}

.panel-btn.accept:hover {
    background: rgba(185, 28, 28, 0.7);
}

.panel-btn.confirm {
    border: 2px solid var(--warning);
    color: #fef08a;
    background: rgba(113, 63, 18, 0.5);
}

.panel-btn.confirm:hover {
    background: rgba(161, 98, 7, 0.7);
}

.panel-btn-label {
    display: block;
}

.panel-btn-subtitle {
    font-size: 0.75rem;
    opacity: 0.75;
}

.panel-footer {
    text-align: center;
    font-size: 0.75rem;
    font-family: monospace;
    opacity: 0.6;
    letter-spacing: 0.1em;
}

.panel-footer.warning { color: var(--danger); }
.panel-footer.confirmation { color: var(--warning); }

/* ============================================================================= */
/* CHIP ICON */
/* ============================================================================= */

.chip-icon {
    display: inline-block;
    vertical-align: middle;
}

.chip-icon.sm { width: 0.75rem; height: 0.75rem; }
.chip-icon.md { width: 1rem; height: 1rem; }
.chip-icon.lg { width: 1.5rem; height: 1.5rem; }

/* ============================================================================= */
/* RED FLASH OVERLAY */
/* ============================================================================= */

.red-flash-overlay {
    position: fixed;
    inset: 0;
    background: rgba(239, 68, 68, 0.3);
    pointer-events: none;
    animation: flash 0.3s ease-out forwards;
}

@keyframes flash {
    0% { opacity: 1; }
    100% { opacity: 0; }
}

/* ============================================================================= */
/* RESPONSIVE */
/* ============================================================================= */

@media (max-width: 600px) {
    .game-container {
        padding: 0.125rem;
        gap: 0.125rem;
    }
    
    .shop-grid {
        gap: 0.25rem;
        padding: 0.25rem;
    }
    
    .orb-bag-grid {
        gap: 0.25rem;
    }
    
    .action-buttons {
        gap: 0.5rem;
        padding: 0.25rem;
    }
    
    .button-3d {
        min-height: 60px;
        font-size: 1rem;
    }
}
"#;
