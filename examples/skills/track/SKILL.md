---
name: track
description: Read, create, update, move, comment on, and break down tasks on a local Track (Trk) Kanban board (`Track.app` / `trk` MCP). Use whenever the user mentions Track, Trk, their task board, backlog, moving/closing a task (e.g. `WRK-*`, `LIF-*`), or asks to track/check/update personal or work tasks.
---

# Track (Trk) — Personal & Work Kanban Board

Track (`Trk`) is a local-first Kanban board backed by SQLite, accessible via the `trk` MCP server (`trk mcp`) and live-synced with `Track.app` / web UI.

## MCP Setup

Register `trk` as a stdio MCP server in your AI client (Claude Code, Codex, Cursor, etc.):

```json
{
  "mcpServers": {
    "trk": {
      "command": "trk",
      "args": ["mcp"]
    }
  }
}
```

If `Track.app` is installed via Homebrew Cask or DMG, `trk` lives at `/Applications/Track.app/Contents/MacOS/trk` (or `/opt/homebrew/bin/trk` when installed via Homebrew).

## Default Spaces & Columns

- **Spaces**: `WRK` (Work), `LIF` (Life) — check `list_spaces` if the user created custom spaces.
- **Columns** (`slug`):
  - `backlog` — Backlog (`Бэклог`)
  - `ready` — Ready to pick (`Можно брать в работу`)
  - `in_progress` — In Progress (`В работе`)
  - `review` — Review (`Ревью`)
  - `testing` — Testing (`Тестирование`)
  - `done` — Done (`Готово`)
- **Priorities** (integer): `0` = none, `1` = urgent, `2` = high, `3` = medium, `4` = low.

## Tool Workflow

1. **Check the board first** before creating duplicates:
   - `get_board_summary` for a quick overview (counts, WIP, overdue, high-priority).
   - `list_tasks` with optional `space`, `status`, `search`, or `label` filters.
   - `get_task` with a key (`WRK-12`) or UUID for description, subtasks, local file/folder `attachments`, and comments.
2. **Create clean tasks** (`create_task`):
   - Pick the right `space` (`WRK` vs `LIF`), concise `title`, useful Markdown `description`, `priority`, `labels`, and optional local `attachments` (`[{ "path": "/abs/or/~/path", "note": "..." }]`).
   - Break multi-step work into `subtasks` right away or with `add_subtask`.
3. **Update progress as you work**:
   - Move tasks with `move_task` (`task`, `status`, optional `comment`).
   - Check off checklist items with `toggle_subtask` (`subtask_id`, `done`).
   - Link or unlink local files and project folders with `add_attachment` / `remove_attachment`.
   - Leave concise Markdown audit notes with `add_comment`.
4. **Never delete tasks unless explicitly asked.** Prefer moving to `done` or archiving via `archive_done_tasks`.
