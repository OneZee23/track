pub const APP_CSS: &str = r#":root {
  color-scheme: dark;
  /* Things 3 Dark Mode exact graphite palette */
  --bg-app: #22252a;
  --bg-sidebar: #191b1f;
  --bg-column: #1b1e23;
  --bg-card: #282c33;
  --bg-card-hover: #2f343d;
  --bg-elevated: #252930;
  --bg-popover: #2a2f37;
  --bg-input: #1e2126;
  --bg-hover: rgba(255, 255, 255, 0.06);
  --bg-active: #33373e;
  --text-active: #f2f4f8;
  --border: #323740;
  --border-subtle: #2a2e35;
  --border-strong: #434956;
  --text-primary: #eceff4;
  --text-secondary: #a0a8b7;
  --text-muted: #6f7787;

  /* Track (Trk) signature warm pleasant green */
  --accent: #38b26e;
  --accent-hover: #42c27a;
  --accent-soft: rgba(56, 178, 110, 0.16);
  --accent-text: #73e2a2;

  /* Things 3 signature semantic palette */
  --t3-blue: #3b9eff;
  --t3-yellow: #ffd52e;
  --t3-coral: #ff3b66;
  --t3-teal: #2ac3b2;
  --t3-sand: #d9be84;
  --t3-green: #4cd964;
  --t3-silver: #8e95a2;

  --danger: #ff5c6c;
  --danger-soft: rgba(255, 92, 108, 0.14);
  --shadow-card: 0 1px 2px rgba(0, 0, 0, 0.28), 0 0 0 1px rgba(255, 255, 255, 0.048);
  --shadow-card-hover: 0 4px 12px rgba(0, 0, 0, 0.36), 0 0 0 1px rgba(255, 255, 255, 0.095);
  --shadow-modal: 0 24px 70px rgba(0, 0, 0, 0.58), 0 0 0 1px rgba(255, 255, 255, 0.08);
  --shadow-popover: 0 12px 32px rgba(0, 0, 0, 0.48), 0 0 0 1px rgba(255, 255, 255, 0.09);
  --radius-sm: 5px;
  --radius-md: 7px;
  --radius-lg: 10px;
  --radius-xl: 13px;
  --sidebar-w: 242px;
  --font-display: "SF Pro Display", -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif;
  --font-sans: "SF Pro Text", -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif;
  --font-mono: "JetBrains Mono", "SF Mono", ui-monospace, Menlo, monospace;
}

[data-theme="light"] {
  color-scheme: light;
  /* Things 3 Light Mode exact palette */
  --bg-app: #ffffff;
  --bg-sidebar: #f5f6f8;
  --bg-column: #f2f4f7;
  --bg-card: #ffffff;
  --bg-card-hover: #fbfcfd;
  --bg-elevated: #ffffff;
  --bg-popover: #ffffff;
  --bg-input: #ffffff;
  --bg-hover: rgba(25, 30, 40, 0.055);
  --bg-active: #e4eaf3;
  --text-active: #1f242c;
  --border: #dfe3ea;
  --border-subtle: #e9ecf1;
  --border-strong: #c5ccd6;
  --text-primary: #22252a;
  --text-secondary: #5c6575;
  --text-muted: #8b94a3;

  --accent: #2ea363;
  --accent-hover: #258d54;
  --accent-soft: rgba(46, 163, 99, 0.13);
  --accent-text: #1f7d49;

  --danger: #e03e52;
  --danger-soft: rgba(224, 62, 82, 0.11);
  --shadow-card: 0 1px 2px rgba(20, 26, 36, 0.09), 0 0 0 1px rgba(20, 26, 36, 0.06);
  --shadow-card-hover: 0 3px 10px rgba(20, 26, 36, 0.12), 0 0 0 1px rgba(20, 26, 36, 0.10);
  --shadow-modal: 0 24px 64px rgba(20, 26, 36, 0.20), 0 0 0 1px rgba(20, 26, 36, 0.07);
  --shadow-popover: 0 10px 28px rgba(20, 26, 36, 0.15), 0 0 0 1px rgba(20, 26, 36, 0.07);
}

* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
  scrollbar-width: none;
  -ms-overflow-style: none;
}

*::-webkit-scrollbar {
  display: none;
  width: 0;
  height: 0;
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
  font-feature-settings: "cv02", "cv03", "cv04", "cv11";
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
  height: 100dvh;
  width: 100vw;
  overflow: hidden;
  padding-top: env(safe-area-inset-top, 0px);
  background: var(--bg-app);
}

/* Sidebar — Things 3 calm vertical navigation */
.sidebar {
  width: var(--sidebar-w);
  flex-shrink: 0;
  background: var(--bg-sidebar);
  border-right: 1px solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  user-select: none;
  transition: transform 0.2s cubic-bezier(0.2, 0.8, 0.2, 1);
  z-index: 40;
}

.sidebar-header {
  padding: 18px 14px 14px 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.brand {
  display: flex;
  align-items: center;
  gap: 10px;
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
  padding: 4px 10px 16px;
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.nav-section-label {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 10px 4px;
  font-size: 11.5px;
  font-weight: 600;
  letter-spacing: -0.005em;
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
  gap: 10px;
  width: 100%;
  height: 32px;
  padding: 0 10px;
  border-radius: var(--radius-md);
  color: var(--text-primary);
  font-size: 13.5px;
  font-weight: 500;
  letter-spacing: -0.008em;
  text-align: left;
  transition: background 0.1s ease, color 0.1s ease;
}

.nav-item:hover {
  background: var(--bg-hover);
}

.nav-item.active {
  background: var(--bg-active);
  color: var(--text-active);
  font-weight: 600;
}

.nav-item svg {
  flex-shrink: 0;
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
  padding: 8px 10px calc(12px + env(safe-area-inset-bottom, 0px));
  border-top: 1px solid var(--border-subtle);
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.sidebar-footer .nav-item {
  color: var(--text-secondary);
  height: 32px;
  font-size: 13px;
  font-weight: 400;
}

.sidebar-footer .nav-item:hover {
  color: var(--text-primary);
}

.offline-pill {
  display: none;
  align-items: center;
  gap: 6px;
  margin: 6px 10px 0;
  font-size: 12px;
  font-weight: 500;
  color: var(--t3-yellow);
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
  padding: 20px 28px 12px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  background: var(--bg-app);
}

.header-top-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.header-title-group {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.view-title {
  font-family: var(--font-display);
  font-size: 25px;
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

.header-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.toolbar-left, .toolbar-right {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

/* Inline search input */
.search-box {
  position: relative;
  display: flex;
  align-items: center;
  width: 244px;
}

.search-box input {
  width: 100%;
  height: 33px;
  padding: 0 30px 0 32px;
  background: var(--bg-input);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  font-size: 13px;
  font-weight: 400;
  letter-spacing: -0.008em;
  color: var(--text-primary);
  outline: none;
  transition: border-color 0.12s ease, box-shadow 0.12s ease;
}

.search-box input::placeholder {
  color: var(--text-muted);
}

.search-box input:focus {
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
  border-radius: 4px;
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

/* Space filter pills */
.space-filter-pills {
  display: flex;
  align-items: center;
  gap: 4px;
}

.filter-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 33px;
  padding: 0 11px;
  border-radius: var(--radius-md);
  font-size: 13px;
  font-weight: 500;
  letter-spacing: -0.008em;
  color: var(--text-secondary);
  background: transparent;
  transition: background 0.1s ease, color 0.1s ease;
}

.filter-pill:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.filter-pill.active {
  background: var(--bg-active);
  color: var(--text-active);
  font-weight: 600;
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
  background: var(--bg-column);
  padding: 2.5px;
  border-radius: var(--radius-md);
  border: 1px solid var(--border-subtle);
}

.segmented button {
  height: 28px;
  padding: 0 11px;
  font-size: 13px;
  font-weight: 500;
  letter-spacing: -0.008em;
  border-radius: 5px;
  color: var(--text-secondary);
  transition: background 0.1s ease, color 0.1s ease;
}

.segmented button.active {
  background: var(--bg-active);
  color: var(--text-active);
  font-weight: 600;
}

.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  height: 33px;
  padding: 0 13px;
  border-radius: var(--radius-md);
  font-size: 13.5px;
  font-weight: 600;
  letter-spacing: -0.01em;
  transition: background 0.1s ease, color 0.1s ease, border-color 0.1s ease;
  white-space: nowrap;
}

.btn-primary {
  background: var(--accent);
  color: #ffffff;
}

.btn-primary:hover {
  background: var(--accent-hover);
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
  transition: background 0.1s ease, color 0.1s ease;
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
  color: var(--text-active);
  font-weight: 600;
}

/* Board — Calm Things 3 graphite columns with generous Jira readability */
.board-wrap {
  flex: 1;
  overflow-x: auto;
  overflow-y: hidden;
  padding: 4px 28px 20px;
  display: flex;
  gap: 14px;
  align-items: flex-start;
  background: var(--bg-app);
}

.column {
  width: 316px;
  min-width: 316px;
  max-height: 100%;
  display: flex;
  flex-direction: column;
  background: var(--bg-column);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  padding: 12px 10px 10px;
  transition: background 0.14s ease, border-color 0.14s ease;
}

.column.drag-over {
  background: var(--accent-soft);
  border-color: var(--accent);
}

.column-header {
  padding: 2px 6px 10px;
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
  opacity: 0.45;
  transition: opacity 0.12s ease;
}

.column:hover .column-actions {
  opacity: 1;
}

.column-body {
  flex: 1;
  overflow-y: auto;
  padding: 2px 2px 6px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-height: 60px;
}

/* Cards — Things 3 calm Regular typography and clean tactile rhythm */
.card {
  background: var(--bg-card);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-card);
  padding: 12px 14px;
  cursor: pointer;
  transition: background 0.1s ease, box-shadow 0.12s ease, opacity 0.12s ease;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.card:hover {
  background: var(--bg-card-hover);
  box-shadow: var(--shadow-card-hover);
}

.card.dragging {
  opacity: 0.35;
}

.card.done-card {
  opacity: 0.65;
}

.card.done-card:hover {
  opacity: 0.94;
}

.card-title {
  font-size: 14px;
  font-weight: 400;
  color: var(--text-primary);
  line-height: 1.42;
  letter-spacing: -0.011em;
  display: -webkit-box;
  -webkit-line-clamp: 4;
  -webkit-box-orient: vertical;
  overflow: hidden;
  word-break: break-word;
}

.card.done-card .card-title {
  text-decoration: line-through;
  color: var(--text-secondary);
}

/* Things 3 delicate rounded tag pills */
.card-tags {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 5px;
}

.t3-tag {
  display: inline-flex;
  align-items: center;
  padding: 1.5px 8px;
  border-radius: 99px;
  font-size: 11.5px;
  font-weight: 500;
  letter-spacing: -0.005em;
  line-height: 1.45;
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
}

.card-key-group {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.space-dot {
  width: 8px;
  height: 8px;
  border-radius: 99px;
  flex-shrink: 0;
}

.card-key {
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
  color: #ffd52e;
  background: rgba(255, 213, 46, 0.14);
}

.age-pill.age-stale {
  color: #ff5c6c;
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
  margin-top: -8px;
}

.quick-add-btn {
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 8px 10px;
  margin-top: 4px;
  border-radius: var(--radius-md);
  color: var(--text-muted);
  font-size: 13px;
  font-weight: 400;
  letter-spacing: -0.008em;
  transition: background 0.1s ease, color 0.1s ease;
}

.quick-add-btn:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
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
  padding: 4px 28px 80px;
}

.list-group-header {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 14px 12px 8px;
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

.list-row {
  display: flex;
  align-items: center;
  gap: 11px;
  min-height: 40px;
  padding: 6px 12px;
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: background 0.08s ease;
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

/* Backdrop */
.backdrop {
  position: fixed;
  inset: 0;
  background: rgba(10, 12, 16, 0.52);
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

.prop-pill {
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
  transition: background 0.1s ease, border-color 0.1s ease, color 0.1s ease;
}

.prop-pill:hover {
  background: var(--bg-hover);
  border-color: var(--border-strong);
  color: var(--text-primary);
}

.prop-pill.filled {
  color: var(--text-primary);
  background: var(--bg-column);
}

/* Floating Popover Menu */
.popover {
  position: fixed;
  min-width: 215px;
  max-width: 290px;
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
  transition: background 0.08s ease, color 0.08s ease;
}

.popover-item:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.popover-item.active {
  color: var(--text-active);
  background: var(--bg-active);
  font-weight: 600;
}

.popover-item .check {
  margin-left: auto;
  color: var(--accent);
  font-size: 13px;
  font-weight: 700;
}

.popover-input-wrap {
  padding: 6px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

/* Task Detail Drawer */
.drawer {
  position: fixed;
  top: 0;
  right: 0;
  bottom: 0;
  width: min(660px, 100vw);
  background: var(--bg-elevated);
  border-left: 1px solid var(--border-subtle);
  box-shadow: -12px 0 40px rgba(0, 0, 0, 0.30);
  z-index: 70;
  display: flex;
  flex-direction: column;
  transform: translateX(100%);
  transition: transform 0.2s cubic-bezier(0.2, 0.85, 0.25, 1);
  padding-top: env(safe-area-inset-top, 0px);
  padding-bottom: env(safe-area-inset-bottom, 0px);
}

.drawer.open {
  transform: translateX(0);
}

.drawer-header {
  height: 56px;
  padding: 0 18px 0 26px;
  border-bottom: 1px solid var(--border-subtle);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-shrink: 0;
}

.drawer-body {
  flex: 1;
  overflow-y: auto;
  padding: 26px 28px 40px;
  display: flex;
  flex-direction: column;
  gap: 20px;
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

.drawer-divider {
  height: 1px;
  background: var(--border-subtle);
}

.section-label {
  font-size: 12.5px;
  font-weight: 600;
  letter-spacing: -0.008em;
  color: var(--text-muted);
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
}

/* Subtasks */
.subtask-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.subtask-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 7px 6px;
  border-radius: var(--radius-md);
  font-size: 14px;
  font-weight: 400;
}

.subtask-row:hover {
  background: var(--bg-hover);
}

.subtask-row.done span {
  text-decoration: line-through;
  color: var(--text-muted);
}

.subtask-row input[type="checkbox"] {
  width: 16px;
  height: 16px;
  accent-color: var(--accent);
  cursor: pointer;
}

.subtask-row .del-st {
  opacity: 0;
  transition: opacity 0.1s ease;
}

.subtask-row:hover .del-st {
  opacity: 1;
}

.ghost-input {
  width: 100%;
  background: transparent;
  border: none;
  outline: none;
  padding: 7px 6px;
  font-size: 13.5px;
  font-weight: 400;
  color: var(--text-primary);
}

.ghost-input::placeholder {
  color: var(--text-muted);
}

/* Comments */
.comment-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.comment-item {
  padding: 10px 13px;
  border-radius: var(--radius-md);
  background: var(--bg-column);
}

.comment-item.activity {
  background: transparent;
  padding: 3px 0;
  font-size: 12px;
  color: var(--text-muted);
  display: flex;
  justify-content: space-between;
  gap: 10px;
}

.comment-meta {
  display: flex;
  justify-content: space-between;
  font-size: 12px;
  color: var(--text-muted);
  margin-bottom: 4px;
  font-weight: 500;
}

.comment-body {
  font-size: 13.5px;
  font-weight: 400;
  white-space: pre-wrap;
  word-break: break-word;
}

.comment-composer {
  display: flex;
  align-items: center;
  gap: 8px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  padding: 4px 8px 4px 12px;
  margin-top: 10px;
  background: var(--bg-input);
}

.comment-composer:focus-within {
  border-color: var(--accent);
}

/* Modals */
.modal-overlay {
  position: fixed;
  inset: 0;
  background: rgba(10, 12, 16, 0.56);
  backdrop-filter: blur(2px);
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
  width: min(720px, 100%);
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
  background: var(--bg-sidebar);
}

.field-input {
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
  color: var(--text-active);
  font-weight: 500;
}

.code-block {
  background: var(--bg-sidebar);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  padding: 10px 12px;
  font-family: var(--font-mono);
  font-size: 12px;
  overflow-x: auto;
  white-space: pre;
  color: var(--text-primary);
  line-height: 1.5;
}

.mcp-agent-card {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.mcp-agent-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
}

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
  background: var(--accent);
  color: #fff;
  box-shadow: 0 8px 24px rgba(56, 178, 110, 0.40);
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
  background: var(--bg-popover);
  color: var(--text-primary);
  border: 1px solid var(--border-strong);
  border-radius: 99px;
  padding: 8px 16px;
  font-size: 13.5px;
  font-weight: 500;
  box-shadow: var(--shadow-popover);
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
    box-shadow: 24px 0 60px rgba(0, 0, 0, 0.45);
  }
  .sidebar.mobile-open {
    transform: translateX(0);
  }
  .mobile-menu-btn {
    display: inline-grid;
  }
  .page-header {
    padding: 12px 14px 10px;
    gap: 10px;
  }
  .view-title {
    font-size: 21px;
  }
  .search-box {
    width: 100%;
    flex: 1;
  }
  .space-filter-pills {
    display: none;
  }
  .desktop-only {
    display: none !important;
  }
  .mobile-col-tabs {
    display: flex;
  }
  .board-wrap {
    padding: 10px 12px 84px;
    overflow-x: hidden;
    overflow-y: auto;
  }
  .column {
    width: 100%;
    min-width: 100%;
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
  .drawer-body {
    padding: 18px 18px 36px;
  }
}
"#;
