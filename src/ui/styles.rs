pub const APP_CSS: &str = r#":root {
  color-scheme: dark;
  --bg-app: #1c1e23;
  --bg-sidebar: #15171b;
  --bg-column: rgba(0, 0, 0, 0.09);
  --bg-card: #292c32;
  --bg-card-hover: #30343b;
  --bg-elevated: #202227;
  --bg-popover: #2d3036;
  --bg-input: rgba(255, 255, 255, 0.055);
  --bg-hover: rgba(255, 255, 255, 0.065);
  --bg-active: #34373d;
  --bg-segment: #41444b;
  --backdrop: rgba(5, 7, 11, 0.48);
  --border: rgba(255, 255, 255, 0.105);
  --border-subtle: rgba(255, 255, 255, 0.075);
  --border-strong: rgba(255, 255, 255, 0.2);
  --text-primary: #f0f1f3;
  --text-secondary: #bec2cc;
  --text-muted: #989eaa;
  --accent: #208453;
  --accent-hover: #258e5c;
  --accent-soft: rgba(77, 194, 132, 0.14);
  --accent-text: #70d39c;
  --danger: #ff7886;
  --danger-soft: rgba(255, 92, 108, 0.12);
  --shadow-card: inset 0 1px 0 rgba(255, 255, 255, 0.045), 0 1px 3px rgba(0, 0, 0, 0.21);
  --shadow-card-hover: inset 0 1px 0 rgba(255, 255, 255, 0.075), 0 4px 9px rgba(0, 0, 0, 0.22);
  --shadow-modal: 0 24px 70px rgba(0, 0, 0, 0.58), 0 0 0 1px rgba(255, 255, 255, 0.08);
  --shadow-popover: 0 12px 32px rgba(0, 0, 0, 0.48), 0 0 0 1px rgba(255, 255, 255, 0.09);
  --radius-md: 8px;
  --radius-lg: 12px;
  --radius-xl: 16px;
  --sidebar-w: 220px;
  --header-top: 22px;
  --gutter: 26px;
  --ease: cubic-bezier(0.2, 0.8, 0.2, 1);
  --motion: 170ms var(--ease);
  --font-display: "SF Pro Display", -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif;
  --font-sans: "SF Pro Text", -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif;
  --font-mono: "JetBrains Mono", "SF Mono", ui-monospace, Menlo, monospace;
}

[data-theme="light"] {
  color-scheme: light;
  --bg-app: #f7f8fa;
  --bg-sidebar: #eef0f3;
  --bg-column: rgba(45, 58, 79, 0.03);
  --bg-card: #fff;
  --bg-card-hover: #fff;
  --bg-elevated: #f2f3f6;
  --bg-popover: #fff;
  --bg-input: rgba(42, 53, 70, 0.055);
  --bg-hover: rgba(42, 53, 70, 0.055);
  --bg-active: #dfe3e9;
  --bg-segment: #fff;
  --backdrop: rgba(21, 26, 35, 0.21);
  --border: rgba(33, 43, 58, 0.12);
  --border-subtle: rgba(33, 43, 58, 0.085);
  --border-strong: rgba(33, 43, 58, 0.22);
  --text-primary: #202329;
  --text-secondary: #535b68;
  --text-muted: #686f7d;
  --accent: #18794b;
  --accent-hover: #146a41;
  --accent-soft: rgba(36, 143, 88, 0.12);
  --accent-text: #147346;
  --danger: #bd2c45;
  --danger-soft: rgba(224, 62, 82, 0.1);
  --shadow-card: 0 1px 3px rgba(20, 26, 36, 0.08), 0 0 0 1px rgba(20, 26, 36, 0.035);
  --shadow-card-hover: 0 4px 10px rgba(20, 26, 36, 0.11), 0 0 0 1px rgba(20, 26, 36, 0.05);
  --shadow-modal: 0 24px 64px rgba(20, 26, 36, 0.20), 0 0 0 1px rgba(20, 26, 36, 0.07);
  --shadow-popover: 0 10px 28px rgba(20, 26, 36, 0.15), 0 0 0 1px rgba(20, 26, 36, 0.07);
}

* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

@supports not selector(::-webkit-scrollbar) {
  * { scrollbar-width: thin; scrollbar-color: transparent transparent; }
  .scrolling { scrollbar-color: var(--border-strong) transparent; }
}

::-webkit-scrollbar {
  width: 6px;
  height: 6px;
}

::-webkit-scrollbar-thumb {
  border: 1px solid transparent;
  background-clip: padding-box;
  border-radius: 9px;
}

.scrolling::-webkit-scrollbar-thumb, ::-webkit-scrollbar-thumb:hover {
  background-color: var(--border-strong);
}

html, body {
  height: 100%;
  background: var(--bg-app);
  color: var(--text-primary);
  font-family: var(--font-sans);
  font-size: 13.5px;
  font-weight: 400;
  line-height: 1.44;
  letter-spacing: -0.009em;
  font-optical-sizing: auto;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  overflow: hidden;
  overscroll-behavior: none;
}

button, input, textarea, select {
  font-family: inherit;
  color: inherit;
}

button {
  background: none;
  border: none;
  cursor: pointer;
  transition: background-color var(--motion), color var(--motion), transform var(--motion);
}

button:focus-visible, [tabindex]:focus-visible, summary:focus-visible, input[type="checkbox"]:focus-visible {
  outline: 2px solid var(--accent-text);
  outline-offset: -2px;
}

button:active:not(:disabled) {
  transform: scale(0.98);
}

svg, .btn-icon {
  flex-shrink: 0;
}

.mono {
  font-family: var(--font-mono);
  font-variant-numeric: tabular-nums;
}

.tabular {
  font-variant-numeric: tabular-nums;
}

/* Shell */
.app-shell {
  display: flex;
  height: 100%;
  height: 100dvh;
  width: 100vw;
  overflow: hidden;
  padding-top: env(safe-area-inset-top, 0px);
  background: var(--bg-app);
}

.is-macos-app {
  --header-top: 38px;
}

.is-macos-app [data-window-drag], .sidebar {
  -webkit-user-select: none;
  user-select: none;
}

.sidebar {
  width: var(--sidebar-w);
  flex-shrink: 0;
  background: var(--bg-sidebar);
  border-right: 1px solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  transition: transform var(--motion);
  z-index: 40;
}

.sidebar-header {
  padding: var(--header-top) 16px 14px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

#cmdTriggerBtn {
  font: 500 12px var(--font-sans);
  padding: 3px 7px;
  border-radius: 6px;
  color: var(--text-secondary);
}

#cmdTriggerBtn:hover {
  background: var(--bg-active);
}

.brand {
  display: flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
}

.brand-icon {
  width: 30px;
  height: 30px;
  border-radius: 7px;
  flex-shrink: 0;
  display: block;
}

.brand-text {
  display: flex;
  align-items: baseline;
  gap: 6px;
  min-width: 0;
}

.brand-name {
  font-family: var(--font-display);
  font-weight: 700;
  font-size: 16px;
  letter-spacing: -0.024em;
  color: var(--text-primary);
}

.brand-sub {
  font-size: 12px;
  font-weight: 500;
  color: var(--text-muted);
}

.sidebar-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 0 9px 16px;
  display: flex;
  flex-direction: column;
  gap: 22px;
}

.nav-section-label {
  padding: 0 10px 5px;
  font-size: 11.5px;
  font-weight: 550;
  color: var(--text-muted);
}

.nav-list {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  height: 30px;
  padding: 0 10px;
  border-radius: var(--radius-md);
  color: var(--text-primary);
  font-size: 13px;
  font-weight: 500;
  letter-spacing: -0.008em;
  text-align: left;
}

.nav-item span:not(.count), .view-title span, .filter-pill span, #settingsSpaces span:first-of-type {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.nav-item:hover {
  background: var(--bg-hover);
}

.nav-item.active {
  background: var(--bg-active);
  box-shadow: inset 0 1px 0 var(--border-subtle);
  font-weight: 600;
}

.nav-item .count {
  margin-left: auto;
  font-family: var(--font-mono);
  font-size: 11.5px;
  font-weight: 500;
  color: var(--text-muted);
  font-variant-numeric: tabular-nums;
}

.nav-item.active .count {
  color: var(--text-secondary);
}

.sidebar-footer {
  padding: 7px 9px calc(9px + env(safe-area-inset-bottom, 0px));
  border-top: 1px solid var(--border-subtle);
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 1px;
}

#addSpaceBtn, .offline-pill {
  grid-column: 1 / -1;
}

.sidebar-footer .nav-item {
  color: var(--text-secondary);
  font-weight: 450;
}

.sidebar-footer .nav-item:hover {
  color: var(--text-primary);
}

#themeLabel {
  position: absolute;
  clip-path: inset(50%);
  width: 1px;
  height: 1px;
  overflow: hidden;
}

.offline-pill {
  display: none;
  align-items: center;
  gap: 6px;
  margin: 6px 10px 0;
  font-size: 12px;
  font-weight: 500;
  color: var(--danger);
}

.offline-pill.visible {
  display: flex;
}

/* Main Area */
.main-area {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-app);
}

/* Header + Filter Toolbar */
.page-header {
  flex-shrink: 0;
  padding: var(--header-top) var(--gutter) 14px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.header-top-row {
  display: flex;
  align-items: center;
  gap: 14px;
}

.header-title-group {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.view-title {
  font-family: var(--font-display);
  font-size: 24px;
  font-weight: 700;
  letter-spacing: -0.026em;
  color: var(--text-primary);
  line-height: 1.18;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  display: flex;
  align-items: center;
  gap: 10px;
}

.toolbar-right {
  display: flex;
  align-items: center;
  gap: 12px;
}

/* Inline search input */
.search-box {
  position: relative;
  display: flex;
  align-items: center;
  width: clamp(160px, 20vw, 270px);
}

.search-box input {
  width: 100%;
  height: 32px;
  padding: 0 32px;
  background: var(--bg-input);
  border: 1px solid transparent;
  border-radius: 99px;
  font-size: 13px;
  font-weight: 400;
  letter-spacing: -0.008em;
  color: var(--text-primary);
  outline: none;
  transition: border-color var(--motion), box-shadow var(--motion), background-color var(--motion);
}

.search-box input::placeholder {
  color: var(--text-muted);
}

.search-box input:placeholder-shown {
  padding-right: 10px;
}

.search-box input:focus {
  background: var(--bg-card);
  border-color: var(--accent);
  box-shadow: 0 0 0 2px var(--accent-soft);
}

.search-box .search-ico {
  position: absolute;
  left: 10px;
  color: var(--text-muted);
  pointer-events: none;
  display: grid;
  place-items: center;
}

.search-box .search-clear {
  position: absolute;
  right: 6px;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  display: none;
  place-items: center;
  color: var(--text-muted);
  font-size: 12px;
}

.search-box .search-clear.visible {
  display: grid;
}

.search-box .search-clear:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

/* Filters and board navigation */
.header-toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
}

.header-toolbar:has(.space-filter-pills:empty):has(#boardScroll[hidden]) {
  display: none;
}

#boardScroll:not([hidden]) {
  margin-left: auto;
  display: flex;
}

#boardScroll .btn-icon {
  width: 28px;
  height: 28px;
}

#boardScroll .btn-icon:disabled {
  opacity: 0.35;
  background: none;
  cursor: default;
}

.space-filter-pills {
  display: flex;
  align-items: center;
  gap: 3px;
  overflow-x: auto;
}

.space-filter-pills:empty, .segmented[hidden] {
  display: none;
}

.filter-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex: none;
  max-width: 220px;
  height: 28px;
  padding: 0 11px;
  border-radius: 99px;
  font-size: 13px;
  font-weight: 500;
  letter-spacing: -0.008em;
  color: var(--text-secondary);
  background: transparent;
}

.filter-pill:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.filter-pill.active {
  background: var(--bg-active);
  color: var(--text-primary);
  font-weight: 600;
}

.toolbar-group-label {
  font-size: 12.5px;
  color: var(--text-muted);
  margin-right: 4px;
  user-select: none;
}

.col-vis-count {
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--text-muted);
  font-variant-numeric: tabular-nums;
}

.mobile-menu-btn {
  display: none;
  width: 34px;
  height: 34px;
  border-radius: var(--radius-md);
  place-items: center;
  color: var(--text-secondary);
}

.mobile-menu-btn:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

/* Buttons & Controls */
.segmented {
  display: inline-flex;
  background: var(--bg-input);
  padding: 3px;
  border-radius: 9px;
}

.segmented button {
  height: 26px;
  min-width: 66px;
  padding: 0 10px;
  font-size: 12.5px;
  font-weight: 500;
  border-radius: 6px;
  color: var(--text-secondary);
}

.segmented button:hover {
  color: var(--text-primary);
}

.segmented button.active {
  background: var(--bg-segment);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.08), 0 1px 3px rgba(0, 0, 0, 0.15);
  color: var(--text-primary);
  font-weight: 600;
}

.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  height: 32px;
  padding: 0 13px;
  border-radius: var(--radius-md);
  font-size: 13.5px;
  font-weight: 600;
  letter-spacing: -0.01em;
  white-space: nowrap;
}

.btn-primary, .fab {
  background: linear-gradient(rgba(255, 255, 255, 0.065), transparent), var(--accent);
  color: #fff;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16), 0 1px 3px rgba(0, 0, 0, 0.13);
}

.btn-primary:hover, .fab:hover {
  background-color: var(--accent-hover);
}

.btn-primary:focus-visible {
  outline-color: #fff;
  outline-offset: -4px;
}

.btn-ghost {
  color: var(--text-secondary);
  border: 1px solid var(--border);
  font-weight: 500;
}

.btn-ghost:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
  border-color: var(--border-strong);
}

.btn-danger {
  color: var(--danger);
}

.btn-danger:hover {
  background: var(--danger-soft);
}

.btn-icon {
  width: 32px;
  height: 32px;
  border-radius: var(--radius-md);
  display: inline-grid;
  place-items: center;
  color: var(--text-secondary);
}

.btn-icon:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.kbd {
  font-family: var(--font-mono);
  font-size: 11px;
  padding: 2px 6px;
  border-radius: 4px;
  background: var(--bg-hover);
  color: var(--text-muted);
}

/* Mobile Column Switcher */
.mobile-col-tabs {
  display: none;
  gap: 6px;
  padding: 8px 14px 10px;
  border-bottom: 1px solid var(--border-subtle);
  overflow-x: auto;
  flex-shrink: 0;
}

.mobile-col-tab {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border-radius: 99px;
  font-size: 13.5px;
  font-weight: 500;
  color: var(--text-secondary);
  white-space: nowrap;
}

.mobile-col-tab.active {
  background: var(--bg-active);
  color: var(--text-primary);
  font-weight: 600;
}

/* Board */
.board-wrap {
  flex: 1;
  min-height: 0;
  overflow-x: auto;
  overflow-y: hidden;
  margin: 0 calc(var(--gutter) - 6px);
  padding-bottom: 16px;
  display: flex;
  gap: 10px;
  align-items: flex-start;
}

@media (prefers-reduced-motion: no-preference) {
  .board-wrap { scroll-behavior: smooth; }
}

.board-wrap.board-compact-cols .column {
  flex: 0 0 clamp(240px, calc((100% - 30px) / 4), 320px);
}

.board-wrap.is-dragging {
  scroll-behavior: auto;
}

.board-wrap:has(.dragging) .column {
  min-height: 100%;
}

.column {
  flex: 0 0 clamp(274px, calc((100% - 30px) / 4), 320px);
  max-height: 100%;
  display: flex;
  flex-direction: column;
  background: var(--bg-column);
  border-radius: var(--radius-xl);
  padding: 6px 0;
  transition: background-color var(--motion), box-shadow var(--motion);
}

.column.empty {
  background: transparent;
}

.column.drag-over {
  background: var(--accent-soft);
  box-shadow: inset 0 0 0 1px var(--accent-text);
}

.column-header {
  padding: 0 10px 2px 12px;
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.column-title {
  font-size: 13.5px;
  font-weight: 600;
  letter-spacing: -0.012em;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.column-count {
  font-family: var(--font-mono);
  font-size: 11.5px;
  font-weight: 500;
  color: var(--text-muted);
  font-variant-numeric: tabular-nums;
}

.column-actions {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 2px;
  opacity: 0.65;
  transition: opacity var(--motion);
}

.column:hover .column-actions, .column:focus-within .column-actions {
  opacity: 1;
}

.column-body {
  min-height: 0;
  overflow-y: auto;
  padding: 4px 6px 2px;
  margin-bottom: 5px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.column-body.scroll-fade-top:not(.scroll-fade-bottom) {
  -webkit-mask-image: linear-gradient(to bottom, transparent 0, #000 16px, #000 100%);
  mask-image: linear-gradient(to bottom, transparent 0, #000 16px, #000 100%);
}

.column-body.scroll-fade-bottom:not(.scroll-fade-top) {
  -webkit-mask-image: linear-gradient(to bottom, #000 0, #000 calc(100% - 20px), transparent 100%);
  mask-image: linear-gradient(to bottom, #000 0, #000 calc(100% - 20px), transparent 100%);
}

.column-body.scroll-fade-top.scroll-fade-bottom {
  -webkit-mask-image: linear-gradient(to bottom, transparent 0, #000 16px, #000 calc(100% - 20px), transparent 100%);
  mask-image: linear-gradient(to bottom, transparent 0, #000 16px, #000 calc(100% - 20px), transparent 100%);
}

.column.empty .column-body {
  padding: 0;
  margin-bottom: 0;
}

/* Space groups inside columns (All Tasks / Focus) */
.space-group {
  display: flex;
  flex-direction: column;
  gap: 0;
}

.space-group + .space-group {
  margin-top: 10px;
  padding-top: 10px;
  border-top: 1px solid var(--border-subtle);
}

.space-group-header {
  display: flex;
  align-items: center;
  gap: 6px;
  height: 24px;
  padding: 0 2px 0 4px;
  margin-bottom: 6px;
  background: transparent;
  border-radius: 6px;
  cursor: pointer;
  user-select: none;
  color: var(--text-secondary);
  transition: color var(--motion);
}

.space-group-header:hover {
  color: var(--text-primary);
}

.space-group-chevron {
  width: 12px;
  height: 12px;
  display: inline-grid;
  place-items: center;
  color: var(--text-muted);
  flex-shrink: 0;
  transition: transform var(--motion), color var(--motion);
}

.space-group-header:hover .space-group-chevron {
  color: var(--text-secondary);
}

.space-group.collapsed .space-group-chevron {
  transform: rotate(-90deg);
}

.space-group-name {
  font-size: 12px;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: inherit;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.space-group-count {
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 500;
  color: var(--text-muted);
  font-variant-numeric: tabular-nums;
  margin-left: 1px;
}

.space-group-add {
  margin-left: auto;
  width: 22px;
  height: 22px;
  border-radius: 6px;
  display: inline-grid;
  place-items: center;
  color: var(--text-muted);
  font-size: 15px;
  line-height: 1;
  opacity: 0;
  transition: opacity var(--motion), background-color var(--motion), color var(--motion);
}

.space-group-header:hover .space-group-add,
.space-group-header:focus-within .space-group-add,
.space-group-add:focus-visible {
  opacity: 1;
}

.space-group-add:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.space-group-cards {
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.space-group.collapsed .space-group-cards {
  display: none;
}

.space-group.collapsed .space-group-header {
  margin-bottom: 0;
}

/* Drag insertion line & cross-column new-group hint */
.drop-indicator {
  height: 2px;
  border-radius: 2px;
  background: var(--accent);
  box-shadow: 0 0 0 1px var(--accent-soft);
  margin: -2px 2px;
  pointer-events: none;
  flex-shrink: 0;
}

.new-space-drop-hint {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 10px;
  margin-top: 4px;
  border-radius: var(--radius-md);
  border: 1px dashed var(--accent-text);
  background: var(--accent-soft);
  color: var(--text-primary);
  font-size: 12.5px;
  font-weight: 500;
  pointer-events: none;
}

.card {
  flex: none;
  background: var(--bg-card);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-card);
  padding: 11px 13px 10px;
  cursor: pointer;
  transition: background-color var(--motion), box-shadow var(--motion), opacity var(--motion), transform var(--motion);
  display: flex;
  flex-direction: column;
  gap: 7px;
}

@media (hover: hover) {
  .card:hover {
    transform: translateY(-1px);
    background: var(--bg-card-hover);
    box-shadow: var(--shadow-card-hover);
  }
}

.card:active {
  transform: scale(0.99);
}

.card.dragging {
  opacity: 0.38;
  transform: scale(0.98);
  cursor: grabbing;
}

.card.completing {
  opacity: 0.45;
  transform: scale(0.985);
}

.card.completing .card-title {
  text-decoration: line-through;
  color: var(--text-secondary);
}

.card-top {
  display: flex;
  align-items: flex-start;
  gap: 7px;
}

.card-check-wrap {
  width: 26px;
  height: 26px;
  margin: -3px 0 -4px -5px;
  display: inline-grid;
  place-items: center;
  flex-shrink: 0;
  cursor: pointer;
  border-radius: 6px;
}

.card-title {
  flex: 1;
  min-width: 0;
  font-size: 14px;
  font-weight: 480;
  color: var(--text-primary);
  line-height: 1.4;
  letter-spacing: -0.011em;
  display: -webkit-box;
  -webkit-line-clamp: 4;
  -webkit-box-orient: vertical;
  overflow: hidden;
  word-break: break-word;
}

.card.done-card .card-title, .list-row.done .list-row-title {
  text-decoration: line-through;
  color: var(--text-secondary);
}

/* Calm neutral tags so space color & urgency stand out */
.card-tags {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 5px;
  padding-left: 22px;
}

.t3-tag {
  display: inline-flex;
  max-width: 100%;
  padding: 1px 7px;
  border-radius: 99px;
  font-size: 11px;
  font-weight: 500;
  line-height: 1.5;
  overflow-wrap: anywhere;
  background: rgba(255, 255, 255, 0.065);
  color: var(--text-secondary);
}

[data-theme="light"] .t3-tag {
  background: rgba(15, 23, 42, 0.055);
  color: var(--text-secondary);
}

.t3-tag.t3-tag-more {
  color: var(--text-muted);
  font-family: var(--font-mono);
  font-variant-numeric: tabular-nums;
}

.card-space-label {
  font-size: 11.5px;
  font-weight: 500;
  color: var(--text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 96px;
}

.subtask-pill {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 1.5px 7px;
  border-radius: 99px;
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 500;
  color: var(--text-secondary);
  background: var(--bg-hover);
  font-variant-numeric: tabular-nums;
}

.card-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding-top: 1px;
  padding-left: 22px;
}

.card-key-group {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.card-key {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  font-family: var(--font-mono);
  font-size: 11.5px;
  font-weight: 500;
  color: var(--text-muted);
  letter-spacing: -0.01em;
  font-variant-numeric: tabular-nums;
}

.card-meta-right {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-left: auto;
  flex-shrink: 0;
}

.card-age {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 11.5px;
  font-weight: 400;
  color: var(--text-muted);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.age-pill {
  display: inline-flex;
  align-items: center;
  padding: 1px 6px;
  border-radius: 99px;
  background: var(--bg-hover);
  color: var(--text-secondary);
  font-family: var(--font-mono);
  font-size: 10.5px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.age-pill.age-warm {
  color: #f1ce87;
  background: rgba(255, 213, 46, 0.14);
}

.age-pill.age-stale {
  color: #ffa5b1;
  background: rgba(255, 59, 102, 0.16);
}

[data-theme="light"] .age-pill.age-warm {
  color: #975a00;
  background: #fff3c4;
}

[data-theme="light"] .age-pill.age-stale {
  color: #c22542;
  background: #ffe3e8;
}

.drawer-timing {
  font-size: 12.5px;
  color: var(--text-muted);
  font-variant-numeric: tabular-nums;
  margin: 4px 0 12px;
}

.quick-add-btn {
  display: flex;
  align-items: center;
  gap: 7px;
  flex-shrink: 0;
  padding: 8px 10px;
  margin: 1px 6px 0;
  border-radius: var(--radius-md);
  color: var(--text-muted);
  font-size: 13px;
  font-weight: 400;
  letter-spacing: -0.008em;
}

.quick-add-btn:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

[data-inline-col] {
  margin: 0 6px;
}

.inline-add-input {
  width: 100%;
  background: var(--bg-card);
  border: 1.5px solid var(--accent);
  border-radius: var(--radius-md);
  padding: 9px 12px;
  font-size: 14px;
  font-weight: 400;
  letter-spacing: -0.01em;
  outline: none;
  color: var(--text-primary);
  margin-top: 4px;
  box-shadow: var(--shadow-card);
}

/* List View — Things 3 clean checklist rhythm */
.list-wrap {
  flex: 1;
  overflow-y: auto;
  padding: 0 calc(var(--gutter) - 10px) 60px;
}

.list-group-header {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 12px 10px 7px;
  margin-bottom: 3px;
  font-size: 13.5px;
  font-weight: 600;
  letter-spacing: -0.012em;
  color: var(--text-primary);
  background: var(--bg-app);
  border-bottom: 1px solid var(--border-subtle);
  position: sticky;
  top: 0;
  z-index: 2;
}

.list-space-header {
  display: flex;
  align-items: center;
  gap: 6px;
  height: 26px;
  padding: 4px 10px 2px 14px;
  margin-top: 4px;
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
}

.list-row {
  display: flex;
  align-items: center;
  gap: 11px;
  min-height: 36px;
  padding: 5px 10px;
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: background-color var(--motion);
}

.list-row:hover {
  background: var(--bg-hover);
}

.list-row-title {
  flex: 1;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  font-size: 14px;
  font-weight: 400;
  letter-spacing: -0.011em;
}

.list-row .card-age {
  min-width: 96px;
  justify-content: flex-end;
}

.list-row .card-key-group {
  min-width: 78px;
}

.list-row .t3-tag {
  max-width: 15%;
  display: block;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.task-check, .switch {
  appearance: none;
  -webkit-appearance: none;
  position: relative;
  flex-shrink: 0;
  cursor: pointer;
  width: 15px;
  height: 15px;
  border-radius: 4.5px;
  border: 1.4px solid var(--text-muted);
  background: transparent;
  transition: background-color var(--motion), border-color var(--motion);
}

.task-check:not(:disabled):hover {
  border-color: var(--accent-text);
  background-color: var(--accent-soft);
}

.task-check::after {
  content: "";
  position: absolute;
  top: 2px;
  left: 4px;
  width: 3px;
  height: 6px;
  border: solid #fff;
  border-width: 0 1.7px 1.7px 0;
  transform: rotate(45deg) scale(0);
  transition: transform var(--motion);
}

.task-check:checked, .task-check:checked:not(:disabled):hover, .switch:checked {
  background-color: var(--accent);
  border-color: var(--accent);
}

.task-check:checked::after {
  transform: rotate(45deg) scale(1);
}

.task-check:disabled {
  cursor: default;
  opacity: 0.72;
}

input[type="checkbox"]:focus-visible {
  outline-offset: 2px;
}

/* Backdrop */
.backdrop {
  position: fixed;
  inset: 0;
  background: var(--backdrop);
  z-index: 60;
  display: none;
}

.backdrop.open {
  display: block;
}

/* Property Pills */
.prop-bar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.prop-bar .prop-pill, #createSpacePill {
  max-width: 100%;
  position: relative;
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 34px;
  padding: 0 12px;
  border-radius: var(--radius-md);
  border: 1px solid var(--border);
  background: transparent;
  color: var(--text-secondary);
  font-size: 13.5px;
  font-weight: 500;
}

.prop-bar .prop-pill:hover, #createSpacePill:hover {
  background: var(--bg-hover);
  border-color: var(--border-strong);
  color: var(--text-primary);
}

.prop-bar .prop-pill span, #createSpacePill span {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.prop-pill.filled {
  color: var(--text-primary);
  background: var(--bg-column);
}

/* Floating Popover Menu */
.popover {
  position: fixed;
  min-width: 215px;
  max-width: min(290px, calc(100vw - 24px));
  max-height: calc(100dvh - 24px);
  overflow-y: auto;
  overflow-wrap: anywhere;
  background: var(--bg-popover);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-popover);
  padding: 6px;
  z-index: 120;
  display: none;
  flex-direction: column;
  gap: 2px;
}

.popover.open {
  display: flex;
}

.popover-item {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  padding: 8px 11px;
  border-radius: var(--radius-md);
  font-size: 14px;
  color: var(--text-secondary);
  text-align: left;
}

.popover-item:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.popover-item.active {
  color: var(--text-primary);
  background: var(--bg-active);
  font-weight: 600;
}

.popover-item .check {
  margin-left: auto;
  color: var(--accent);
  font-size: 13px;
  font-weight: 700;
}

.popover-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 5px 10px 6px;
  font-size: 11.5px;
  font-weight: 600;
  color: var(--text-muted);
  border-bottom: 1px solid var(--border-subtle);
  margin-bottom: 2px;
}

.popover-note {
  margin-left: auto;
  font-size: 11px;
  color: var(--text-muted);
  font-weight: 400;
}

.popover-sep {
  height: 1px;
  background: var(--border-subtle);
  margin: 4px 6px;
}

.popover-input-wrap {
  padding: 6px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

/* Task detail */
.drawer {
  position: fixed;
  inset: 0 0 0 auto;
  width: min(580px, 100vw);
  background: var(--bg-elevated);
  z-index: 70;
  display: flex;
  flex-direction: column;
  transform: translateX(100%);
  transition: transform 200ms var(--ease), box-shadow 200ms var(--ease);
  padding-top: env(safe-area-inset-top, 0px);
  padding-bottom: env(safe-area-inset-bottom, 0px);
}

.drawer.open {
  transform: translateX(0);
  box-shadow: var(--shadow-modal);
}

.drawer-header {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 12px 18px 12px 25px;
  border-bottom: 1px solid var(--border-subtle);
}

.is-macos-app .drawer-header {
  padding-top: var(--header-top);
}

#drawerKeyBadge {
  display: flex;
}

.drawer-body, .settings-body {
  overflow-y: auto;
  padding: 22px 24px 32px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.drawer-body > *, .settings-body > * {
  flex-shrink: 0;
}

.drawer-intro textarea {
  display: block;
  resize: none;
  min-height: 0;
  overflow: hidden;
}

.clean-title-input {
  width: 100%;
  background: transparent;
  border: none;
  outline: none;
  font-family: var(--font-display);
  font-size: 21px;
  font-weight: 700;
  letter-spacing: -0.024em;
  color: var(--text-primary);
  line-height: 1.3;
}

.clean-title-input::placeholder {
  color: var(--text-muted);
  font-weight: 500;
}

.clean-desc-input {
  width: 100%;
  background: transparent;
  border: none;
  outline: none;
  resize: none;
  font-size: 14px;
  font-weight: 400;
  line-height: 1.58;
  letter-spacing: -0.008em;
  color: var(--text-primary);
  min-height: 84px;
}

.clean-desc-input::placeholder {
  color: var(--text-muted);
}

/* Description Markdown preview & editor */
.desc-block {
  position: relative;
  margin-top: 8px;
}

.desc-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  min-height: 22px;
  margin-bottom: 4px;
}

.desc-head-hint {
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.03em;
  text-transform: uppercase;
  color: var(--text-muted);
  opacity: 0;
  transition: opacity var(--motion);
}

.desc-edit-btn {
  font-size: 12px !important;
  opacity: 0.72;
  transition: opacity var(--motion), color var(--motion);
}

.desc-block:hover .desc-head-hint,
.desc-block.editing .desc-head-hint,
.desc-block:focus-within .desc-head-hint {
  opacity: 0.9;
}

.desc-block:hover .desc-edit-btn,
.desc-block.editing .desc-edit-btn {
  opacity: 1;
}

.desc-block:not(.editing) #drawerDescription {
  display: none;
}

.desc-block.editing #drawerDescView {
  display: none;
}

.desc-block.editing #drawerDescription {
  background: var(--bg-card);
  border-radius: var(--radius-md);
  padding: 10px 12px;
  box-shadow: inset 0 0 0 1px var(--border-strong);
  font-family: var(--font-sans);
  min-height: 110px;
}

.desc-preview {
  min-height: 36px;
  padding: 2px 0;
  border-radius: var(--radius-md);
  cursor: text;
  transition: background-color var(--motion);
}

.desc-preview.empty {
  color: var(--text-muted);
  font-size: 14px;
  line-height: 1.58;
}

.desc-preview:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 4px;
}

/* Calm Things 3 / Apple Notes Markdown typography */
.md-content {
  font-size: 14px;
  line-height: 1.6;
  letter-spacing: -0.008em;
  color: var(--text-primary);
  overflow-wrap: anywhere;
}

.md-content > *:first-child { margin-top: 0; }
.md-content > *:last-child { margin-bottom: 0; }

.md-content p {
  margin: 0 0 10px;
}

.md-content h1,
.md-content h2,
.md-content h3,
.md-content h4 {
  font-family: var(--font-display);
  font-weight: 650;
  letter-spacing: -0.02em;
  color: var(--text-primary);
  line-height: 1.32;
  margin: 16px 0 7px;
}

.md-content h1 { font-size: 18px; }
.md-content h2 { font-size: 15.5px; }
.md-content h3 { font-size: 14.5px; }
.md-content h4 { font-size: 13.5px; color: var(--text-secondary); }

.md-content strong {
  font-weight: 650;
  color: var(--text-primary);
}

.md-content em {
  font-style: italic;
}

.md-content del {
  color: var(--text-muted);
  text-decoration: line-through;
}

.md-content ul,
.md-content ol {
  margin: 0 0 10px;
  padding-left: 20px;
}

.md-content li {
  margin: 3.5px 0;
}

.md-content li > ul,
.md-content li > ol {
  margin: 3px 0 2px;
}

.md-content ul.md-checklist {
  list-style: none;
  padding-left: 0;
}

.md-content li.md-check-item {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  margin: 4px 0;
}

.md-content li.md-check-item input.task-check {
  margin-top: 3px;
}

.md-content li.md-check-item.checked > span {
  color: var(--text-muted);
  text-decoration: line-through;
}

.md-content code {
  font-family: var(--font-mono);
  font-size: 12.5px;
  padding: 1.5px 5px;
  border-radius: 5px;
  background: var(--bg-input);
  color: var(--text-primary);
}

.md-content pre {
  margin: 10px 0;
  padding: 10px 12px;
  border-radius: var(--radius-md);
  background: var(--bg-input);
  border: 1px solid var(--border-subtle);
  overflow-x: auto;
}

.md-content pre code {
  padding: 0;
  background: transparent;
  font-size: 12.5px;
  line-height: 1.55;
  white-space: pre;
}

.md-content blockquote {
  margin: 10px 0;
  padding: 2px 0 2px 12px;
  border-left: 2.5px solid var(--accent);
  color: var(--text-secondary);
}

.md-content hr {
  border: none;
  height: 1px;
  background: var(--border-subtle);
  margin: 14px 0;
}

.md-content a {
  color: var(--accent-text);
  text-decoration: underline;
  text-underline-offset: 2px;
  text-decoration-color: color-mix(in srgb, var(--accent-text) 45%, transparent);
}

.md-content a:hover {
  color: var(--text-primary);
  text-decoration-color: currentColor;
}

.md-content table {
  width: 100%;
  border-collapse: collapse;
  margin: 10px 0;
  font-size: 13px;
}

.md-content th,
.md-content td {
  padding: 6px 10px;
  border: 1px solid var(--border-subtle);
  text-align: left;
}

.md-content th {
  background: var(--bg-input);
  font-weight: 600;
}

/* Local files & folders attachments */
.attachment-group.drag-active {
  box-shadow: inset 0 0 0 1.5px var(--accent);
  background: var(--accent-soft);
}

.attachment-row {
  gap: 10px;
  padding-block: 8px;
}

.attachment-row:hover {
  background: var(--bg-hover);
}

.att-icon {
  flex: none;
  width: 28px;
  height: 28px;
  border-radius: 7px;
  display: grid;
  place-items: center;
  background: var(--bg-input);
  color: var(--text-secondary);
}

.att-icon.dir {
  color: #4EA8FF;
  background: rgba(78, 168, 255, 0.13);
}

.att-icon.file {
  color: var(--accent-text);
  background: var(--accent-soft);
}

.att-icon.missing {
  color: var(--danger);
  background: var(--danger-soft);
}

.att-main {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
  cursor: pointer;
}

.att-title-line {
  display: flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
}

.att-name {
  font-size: 13.5px;
  font-weight: 550;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.attachment-row.missing .att-name {
  color: var(--text-muted);
}

.att-meta-pill {
  flex: none;
  font-family: var(--font-mono);
  font-size: 10.5px;
  padding: 1px 5px;
  border-radius: 4px;
  background: var(--bg-input);
  color: var(--text-muted);
}

.att-meta-pill.missing {
  background: var(--danger-soft);
  color: var(--danger);
}

.att-path {
  font-family: var(--font-mono);
  font-size: 11.5px;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.att-note {
  font-size: 12px;
  color: var(--text-secondary);
  margin-top: 1px;
}

.att-actions {
  display: flex;
  align-items: center;
  gap: 2px;
  flex: none;
}

.att-actions .btn-icon {
  width: 26px;
  height: 26px;
  color: var(--text-muted);
}

.att-actions .btn-icon.att-del:hover {
  background: var(--danger-soft);
  color: var(--danger);
}

@media (hover: hover) {
  .att-actions { opacity: 0; transition: opacity var(--motion); }
  .attachment-row:hover .att-actions,
  .attachment-row:focus-within .att-actions { opacity: 1; }
}

.attach-pick-row {
  gap: 8px;
}

.attach-drop-hint {
  margin-left: auto;
  font-size: 11.5px;
  font-weight: 400;
  color: var(--text-muted);
}

.attach-plus {
  width: 15px;
  font-size: 18px;
  text-align: center;
  color: var(--accent-text);
}

.attach-pill {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--text-muted);
  font-variant-numeric: tabular-nums;
}

.create-attachments {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 4px;
}

.create-attachments:empty {
  display: none;
}

.create-att-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  max-width: 100%;
  padding: 3px 8px;
  border-radius: 6px;
  background: var(--bg-input);
  font-size: 12px;
  color: var(--text-secondary);
}

.create-att-chip span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.create-att-chip button {
  color: var(--text-muted);
  font-size: 11px;
  padding: 0 2px;
}

.create-att-chip button:hover {
  color: var(--danger);
}

.sync-dot {
  width: 7px;
  height: 7px;
  border-radius: 99px;
  flex-shrink: 0;
}

.sync-dot.auto {
  background: #38B26E;
  box-shadow: 0 0 0 2.5px rgba(56, 178, 110, 0.16);
}

.sync-dot.locked {
  background: #F1B74A;
  box-shadow: 0 0 0 2.5px rgba(241, 183, 74, 0.16);
}

.sync-links-row {
  cursor: default;
}

.sync-links-row:hover {
  background: transparent;
}

.sync-links-list {
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 5px;
}

.sync-link-chip {
  display: inline-flex;
  align-items: center;
  max-width: 200px;
  padding: 1.5px 8px;
  border-radius: 99px;
  background: var(--bg-input);
  color: var(--text-secondary);
  font-size: 11.5px;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  text-decoration: none;
  transition: background-color var(--motion), color var(--motion);
}

a.sync-link-chip:hover {
  background: var(--accent-soft);
  color: var(--accent-text);
}

.drop-overlay {
  position: absolute;
  inset: 0;
  display: none;
  place-items: center;
  background: color-mix(in srgb, var(--bg-elevated) 82%, transparent);
  -webkit-backdrop-filter: blur(4px);
  backdrop-filter: blur(4px);
  z-index: 20;
  pointer-events: none;
}

.drawer.file-drag-over .drop-overlay {
  display: grid;
}

.drop-overlay-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 24px 32px;
  border-radius: var(--radius-xl);
  border: 1.5px dashed var(--accent);
  background: var(--bg-card);
  color: var(--accent-text);
  font-size: 14px;
  font-weight: 600;
  box-shadow: var(--shadow-modal);
}

/* Inset groups */
.section-label {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.035em;
  color: var(--text-muted);
  text-transform: uppercase;
  margin: 0 14px 6px;
}

.group {
  border-radius: var(--radius-lg);
  background: var(--bg-card);
  overflow: hidden;
}

.group-row {
  position: relative;
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  min-height: 40px;
  padding: 6px 14px;
  font-size: 13.5px;
  text-align: left;
  overflow-wrap: anywhere;
  transition: background-color var(--motion);
}

.group-row + .group-row::before, .mcp-agent-card + .mcp-agent-card summary::before,
.group > div:not(:empty) + .group-row::before {
  content: "";
  position: absolute;
  top: 0;
  left: 14px;
  right: 14px;
  height: 1px;
  background: var(--border-subtle);
}

button.group-row:hover, summary:hover, .subtask-row:hover, .column-setting:hover {
  background: var(--bg-hover);
}

button.group-row:active {
  background: var(--bg-active);
  transform: none;
}

.prop-value, #settingsSpaces .mono, .mcp-agent-card summary span {
  margin-left: auto;
  color: var(--text-secondary);
  font-size: 13px;
}

.prop-value {
  display: flex;
  justify-content: flex-end;
  align-items: center;
  flex-wrap: wrap;
  gap: 5px;
  min-width: 0;
  text-align: right;
}

.prop-pill.group-row::after, .mcp-agent-card summary::after, #settingsSpaces button::after {
  content: "";
  flex: none;
  width: 6px;
  height: 6px;
  border: solid var(--text-muted);
  border-width: 1.5px 1.5px 0 0;
  transform: rotate(45deg);
  transition: transform var(--motion);
}

.subtask-row span {
  flex: 1;
}

.subtask-row.done span {
  text-decoration: line-through;
  color: var(--text-muted);
}

.del-st, .column-setting .btn-icon {
  height: 26px;
  width: 26px;
  font-size: 12px;
  color: var(--text-muted);
}

.del-st:hover, .column-setting .btn-icon:hover {
  background: var(--danger-soft);
  color: var(--danger);
}

@media (hover: hover) {
  .del-st { opacity: 0; transition: opacity var(--motion); }
  .subtask-row:hover .del-st, .subtask-row:focus-within .del-st { opacity: 1; }
}

#addSubtaskForm > span {
  width: 15px;
  font-size: 18px;
  text-align: center;
  color: var(--accent-text);
}

.ghost-input {
  flex: 1;
  min-width: 0;
  background: transparent;
  border: none;
  outline: none;
  padding: 5px 0;
  font-size: 13.5px;
}

.ghost-input::placeholder, .field-input::placeholder {
  color: var(--text-muted);
}

.group-row:has(.ghost-input:focus) {
  background: var(--accent-soft);
}

.comment-item {
  display: block;
  padding-block: 11px;
}

.comment-item.activity, .comment-meta {
  display: flex;
  justify-content: space-between;
  gap: 10px;
  font-size: 12px;
  color: var(--text-muted);
}

.comment-meta {
  margin-bottom: 4px;
}

.comment-meta span:first-child {
  font-weight: 600;
  color: var(--text-secondary);
}

.comment-item.activity span:last-child, .comment-meta span:last-child {
  white-space: nowrap;
}

.comment-body {
  font-size: 13.5px;
  line-height: 1.55;
}

.comment-body.md-content p {
  margin: 0 0 6px;
}

.comment-body.md-content > *:last-child {
  margin-bottom: 0;
}

.text-action {
  color: var(--accent-text);
  font-size: 13px;
  font-weight: 500;
}

.text-action:hover {
  color: var(--text-primary);
}

/* Modals */
.modal-overlay {
  position: fixed;
  inset: 0;
  background: var(--backdrop);
  -webkit-backdrop-filter: blur(3px);
  backdrop-filter: blur(3px);
  z-index: 80;
  display: none;
  align-items: flex-start;
  justify-content: center;
  padding: max(9vh, 28px) 16px 24px;
  overflow-y: auto;
}

.modal-overlay.open {
  display: flex;
}

.modal {
  width: min(600px, 100%);
  background: var(--bg-elevated);
  border-radius: var(--radius-xl);
  box-shadow: var(--shadow-modal);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.modal-lg {
  width: min(640px, 100%);
  max-height: 92vh;
  max-height: 92dvh;
}

.composer-top {
  padding: 16px 18px 8px 22px;
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.composer-body {
  padding: 8px 22px 16px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.composer-pills {
  padding: 0 22px 18px;
}

.composer-footer {
  padding: 12px 18px 12px 22px;
  border-top: 1px solid var(--border-subtle);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-shrink: 0;
  font-size: 12px;
  color: var(--text-muted);
}

.field-input {
  min-width: 0;
  background: var(--bg-input);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  padding: 8px 11px;
  font-size: 14px;
  color: var(--text-primary);
  outline: none;
  width: 100%;
}

.field-input:focus {
  border-color: var(--accent);
}

/* Command Palette */
.cmd-input {
  width: 100%;
  padding: 16px 20px;
  font-size: 15.5px;
  background: transparent;
  border: none;
  border-bottom: 1px solid var(--border-subtle);
  outline: none;
  color: var(--text-primary);
}

.cmd-list {
  max-height: 380px;
  overflow-y: auto;
  padding: 8px;
}

.cmd-item {
  display: flex;
  align-items: center;
  gap: 11px;
  width: 100%;
  padding: 10px 14px;
  border-radius: var(--radius-md);
  text-align: left;
  font-size: 14px;
  color: var(--text-secondary);
}

.cmd-item:hover, .cmd-item.selected {
  background: var(--bg-active);
  color: var(--text-primary);
  font-weight: 500;
}

/* Settings */
#settingsModal {
  align-items: center;
  padding-block: 16px;
}

.settings-header {
  position: relative;
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 52px;
  border-bottom: 1px solid var(--border-subtle);
}

.settings-body {
  padding-block: 18px;
  gap: 18px;
}

.settings-header h1 {
  font-size: 15px;
  font-weight: 600;
}

.settings-header .btn-icon {
  position: absolute;
  right: 14px;
}

.mcp-agent-card summary {
  list-style: none;
  cursor: pointer;
}

.mcp-agent-card summary::-webkit-details-marker {
  display: none;
}

.mcp-agent-card[open] summary::after {
  transform: rotate(135deg);
}

.mcp-agent-card .text-action {
  margin: 10px 14px 13px;
}

.code-block {
  margin: 0 14px;
  border-radius: var(--radius-md);
  padding: 10px 12px;
  background: var(--bg-app);
  font-family: var(--font-mono);
  font-size: 12px;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  line-height: 1.55;
}

.column-setting label {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12.5px;
  color: var(--text-secondary);
  cursor: pointer;
}

.switch {
  width: 33px;
  height: 20px;
  background: var(--border-strong);
  border: none;
  border-radius: 99px;
}

.switch::after {
  content: "";
  position: absolute;
  top: 2px;
  left: 2px;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: white;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.18);
  transition: transform var(--motion);
}

.switch:checked::after {
  transform: translateX(13px);
}

#addColumnForm {
  padding-block: 10px;
  gap: 8px;
}

#addColumnForm .field-input {
  height: 31px;
  font-size: 13px;
  padding: 4px 8px;
}

#newColName { flex: 1; }
#newColSlug { width: 24%; }
#addColumnForm #newColColor { width: 34px; padding: 3px; }

/* Auth Gate */
.auth-gate {
  position: fixed;
  inset: 0;
  background: var(--bg-app);
  z-index: 120;
  display: none;
  place-items: center;
  padding: 20px;
}

.auth-gate.open {
  display: grid;
}

.auth-box {
  width: min(380px, 100%);
  background: var(--bg-elevated);
  border-radius: var(--radius-xl);
  padding: 26px;
  display: flex;
  flex-direction: column;
  gap: 14px;
  box-shadow: var(--shadow-modal);
}

/* Mobile FAB */
.fab {
  display: none;
  position: fixed;
  right: 18px;
  bottom: calc(18px + env(safe-area-inset-bottom, 0px));
  width: 54px;
  height: 54px;
  border-radius: 99px;
  z-index: 45;
  place-items: center;
}

/* Toast */
.toast-container {
  position: fixed;
  bottom: calc(20px + env(safe-area-inset-bottom, 0px));
  left: 50%;
  transform: translateX(-50%);
  z-index: 130;
  display: flex;
  flex-direction: column;
  gap: 6px;
  pointer-events: none;
}

.toast {
  display: inline-flex;
  align-items: center;
  gap: 12px;
  pointer-events: auto;
  background: var(--bg-popover);
  color: var(--text-primary);
  border: 1px solid var(--border-strong);
  border-radius: 99px;
  padding: 8px 16px;
  font-size: 13.5px;
  font-weight: 500;
  box-shadow: var(--shadow-popover);
}

.toast-action {
  color: var(--accent-text);
  font-size: 13px;
  font-weight: 600;
  padding: 2px 8px;
  margin-right: -4px;
  border-radius: 99px;
  cursor: pointer;
}

.toast-action:hover {
  background: var(--accent-soft);
}

@media (min-width: 769px) and (max-width: 1020px) {
  :root { --sidebar-w: 200px; --gutter: 18px; }
  .header-top-row { gap: 10px; }
  .view-title { font-size: 21px; }
  .toolbar-right { gap: 8px; }
  .search-box { width: 150px; }
  .segmented button { min-width: 56px; padding: 0 7px; }
  .sidebar-footer .nav-item { padding-inline: 6px; gap: 6px; }
}

/* Mobile / iPhone */
@media (max-width: 768px) {
  .sidebar {
    position: fixed;
    top: 0;
    left: 0;
    bottom: 0;
    transform: translateX(-100%);
    padding-top: env(safe-area-inset-top, 0px);
    z-index: 65;
  }
  .sidebar.mobile-open {
    box-shadow: var(--shadow-modal);
    transform: translateX(0);
  }
  .mobile-menu-btn {
    display: inline-grid;
  }
  .page-header {
    padding: 12px 14px 10px;
    gap: 10px;
  }
  .header-top-row {
    flex-wrap: wrap;
    gap: 8px;
  }
  .header-title-group, .view-title {
    gap: 5px;
  }
  .view-title {
    font-size: 20px;
  }
  .segmented button {
    min-width: 56px;
    padding-inline: 7px;
  }
  #newTaskBtn {
    display: none;
  }
  .list-row {
    gap: 7px;
  }
  .list-row .card-age, .list-row .card-key-group {
    min-width: auto;
  }
  .list-row .t3-tag, .list-row .card-key-group > span:first-child {
    display: none;
  }
  .list-row-title {
    white-space: normal;
    overflow-wrap: anywhere;
  }
  .search-box {
    order: 3;
    flex: 0 0 100%;
  }
  .header-toolbar {
    display: none;
  }
  .desktop-only {
    display: none !important;
  }
  .mobile-col-tabs {
    display: flex;
  }
  .board-wrap {
    margin: 0;
    padding: 10px 12px 84px;
    overflow-x: hidden;
    overflow-y: auto;
  }
  .column {
    flex-basis: 100%;
    background: transparent;
    max-height: none;
    display: none;
  }
  .column.mobile-active {
    display: flex;
  }
  .column-header {
    display: none;
  }
  .list-wrap {
    padding: 4px 8px 84px;
  }
  .fab {
    display: grid;
  }
  .drawer {
    width: 100vw;
    border-left: none;
  }
  .drawer-body, .settings-body {
    padding: 18px 14px 32px;
  }
  .column-setting label {
    font-size: 0;
    gap: 0;
  }
  #addColumnForm {
    flex-wrap: wrap;
  }
  #newColName {
    flex-basis: 100%;
  }
  #newColSlug {
    flex: 1;
  }
  .modal-overlay {
    padding-inline: 10px;
  }
  .composer-footer {
    padding: 12px 14px;
  }
  .column-body {
    overflow: visible;
  }
}

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    transition: none !important;
    animation: none !important;
    scroll-behavior: auto !important;
  }
  .card:hover, .card:active, .card.dragging, button:active:not(:disabled) {
    transform: none;
  }
}
"#;
