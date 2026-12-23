# Changelog

All notable changes to **Track (Trk)** are documented in this file.

Each release lists its date (`YYYY-MM-DD`) and highlights grouped by **Added**, **Changed**, and **Fixed**.

---

## [0.0.4] - 2026-12-23

### Added
- **Space grouping inside columns & list view**: «Все задачи» and «Фокус» now group tasks by space (`Работа`, `Жизнь`, `OKgpt`, etc.) inside each column and status section by default, with sticky collapsible space headers, per-group `+` quick create, and a toolbar toggle (`По пространствам` / `Без группировки`) persisted in `localStorage`.
- **1-click completion on cards + 6-second Undo toast**: permanent checkbox on every card (left of title, 26×26 click target) with subtle visual completion feedback and an interactive Undo toast that restores `status`, `position`, and `manual_status_lock` atomically via `expected_revision` so accidental clicks never break ambient Track Sync.
- **Right-click status menu**: right-clicking any board card or list row opens a status picker right at the cursor to move tasks to any column in 2 clicks.
- **Per-space column visibility & 4-column default for `LIF` («Жизнь»)**: hides empty `review` and `testing` columns by default for `LIF` so all 4 columns fit simultaneously at 1280px without horizontal scrolling; columns containing tasks are always shown automatically, and any space can be customized via the toolbar `Колонки` popover.
- **Last active view persistence**: remembers your last opened view or space (`trk_nav_v1`) across restarts.

### Changed
- **Calm neutral tags**: switched card/list tags to subtle monochrome pills (dark & light themes), capped at 2 tags + `+N`, and suppressed tags that duplicate the task's space name or key.
- **Upgraded Drag-and-Drop**: smooth horizontal and vertical edge auto-scrolling, crisp 2px insertion indicator, group-aware drop positioning with cross-column new-group hints, scroll position preservation across renders, and SSE reload deferral while dragging.
- **Asset freshness**: added `Cache-Control: no-cache` to `/assets/app.css` and `/assets/app.js` so `WKWebView` picks up UI upgrades immediately.

---

## [0.0.3] - 2026-12-22

### Added
- **Ambient Sync Core (SQLite + MCP + REST)**:
  - Atomic optimistic locking via `tasks.revision` (`expected_revision` on `update_task`, `move_task`, and `apply_sync_event`).
  - Human-priority protection via `tasks.manual_status_lock`: moving a card manually pins its status so background sync never fights your board, while keeping a one-click **«Автосинк»** (`Включён` / `Закреплён вручную`) toggle inside the task drawer.
  - Activity freshness tracking (`tasks.last_work_at`) updated on task work and comments.
  - External entity links (`task_links` table) supporting threads, GitHub PRs, Jira issues, and git branches (`t3_thread`, `github_pr`, `jira_issue`, `git_branch`), surfaced as compact chips in the task drawer when present.
  - Idempotent mutation ledger (`sync_operations` table with `operation_id UNIQUE`) and new **`apply_sync_event`** MCP tool (16 MCP tools total) + `POST /api/sync/event` HTTP endpoint for safe, deduplicated background reconciliation.

---

## [0.0.2] - 2026-12-21

### Added
- **Markdown in task descriptions & comments**: headings (`#`–`####`), bold, italic, strikethrough, lists, tables, blockquotes, inline/fenced code blocks, XSS-safe rendering, and clickable external links that open in the default macOS browser.
- **Interactive Markdown checklists**: `- [ ]` / `- [x]` checkboxes inside task descriptions can be toggled directly in preview mode with instant persistence.
- **Local files & folders attachments**: link local files and entire project folders to any task without copying bytes into SQLite, complete with live disk metadata (file size, folder item count, missing-path badge).
- **Native macOS attachment workflows**:
  - Native `NSOpenPanel` picker supporting both files and folders with multi-selection (`/api/system/pick-paths`, desktop-only).
  - Native **Finder Drag & Drop** onto `Track.app` (attaches to the open task, adds to the Create Task modal, or opens a new task composer pre-populated with dropped items while preserving HTML5 Kanban card drag-and-drop).
  - Manual path entry (`~/...`, `file://...`, quoted paths), click-to-open, **Reveal in Finder**, copy path, and safe detach (never deletes files on disk).
- **MCP attachment tools**: `add_attachment` and `remove_attachment` tools (15 MCP tools total), plus `attachments` support in `create_task` and `get_task` so AI agents get direct local filesystem context.
- **Keyboard shortcut `N`** alongside `C` to quickly create a task, plus horizontal column scroll buttons on narrower screens.

### Changed
- **Things 3 × Telegram macOS visual polish**:
  - Seamless integrated macOS titlebar with traffic lights aligned inside the sidebar.
  - Refined dark and light palettes, quieter columns, elevated cards, compact navigation, and grouped inset detail/settings sections.
  - Refined app icon (`assets/icon.svg`, `assets/icon-1024.png`, `assets/AppIcon.icns`) with balanced macOS squircle padding and checkmark proportions.
- **Native macOS window lifecycle**: pressing `⌘W` or clicking the red close button now hides the window while keeping Track (and its embedded HTTP/MCP server) running in the Dock, just like Things 3 and Telegram; clicking the Dock icon or `Window → Показать Track` restores the window instantly, while `⌘Q` quits completely.
- **Release notes automation**: GitHub Release workflow now extracts the matching dated section from `CHANGELOG.md` automatically.

### Fixed
- Preserved in-progress edits when pressing `Escape` immediately after typing in the task drawer; `Escape` now cleanly exits Markdown description edit mode before closing the drawer.

---

## [0.0.1] - 2026-12-21

### Added
- Initial open-source release of **Track (Trk)** — native macOS desktop app (`Track.app`) powered by `tao`, `wry`, and `muda` (zero Electron, zero Node.js).
- Things 3-inspired calm dark and light themes with SF Pro and JetBrains Mono typography, Board & List views, Focus view, Archive/Logbook, subtasks, comments, priorities, labels, and `⌘K` command palette.
- Built-in Model Context Protocol (MCP `2025-03-26`) server over `stdio` (`trk mcp`) and Streamable HTTP (`POST /mcp`) with 13 core tools and 2 resources (`trk://board/summary`, `trk://board/tasks`).
- Atomic SQLite (`IMMEDIATE`) transactions for cross-process task key allocation (`WRK-*`, `LIF-*`) and live SSE sync between `Track.app` and `trk mcp`.
- Security hardening: `Origin` enforcement (no wildcard CORS), refusal of unauthenticated non-loopback binds without explicit opt-in, Bearer/cookie-only auth, `HttpOnly; SameSite=Lax` cookies with `Secure` under HTTPS proxies, and `405 Method Not Allowed` on `GET /mcp`.
- Automated CI & Release GitHub Actions workflows, Linux headless build (`--no-default-features`), Docker image, Homebrew tap packaging (`OneZee23/homebrew-tap`), and portable AI agent skill template (`examples/skills/track/SKILL.md`).
