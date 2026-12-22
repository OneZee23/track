<p align="center">
  <img src="assets/icon-1024.png" width="96" height="96" alt="Track icon" />
</p>

<h1 align="center">Track (Trk)</h1>

<p align="center">
  <strong>Local-first Kanban board &amp; MCP server for AI agents — in pure Rust.</strong>
</p>

<p align="center">
  <a href="https://github.com/OneZee23/track/releases"><img src="https://img.shields.io/github/v/release/OneZee23/track?style=flat-square&color=34A853" alt="Latest Release" /></a>
  <a href="https://github.com/OneZee23/track/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/OneZee23/track/ci.yml?style=flat-square" alt="CI" /></a>
  <img src="https://img.shields.io/badge/macOS-12%2B%20Apple%20Silicon-000000?style=flat-square&logo=apple" alt="macOS 12+ Apple Silicon" />
  <img src="https://img.shields.io/badge/Rust-1.92%2B-orange?style=flat-square&logo=rust" alt="Rust 1.92+" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="docs/screenshot-dark.png" width="920" alt="Track macOS Kanban board" />
</p>

## Why Track?

Most Kanban tools either live in someone else's cloud, ship a 300 MB Electron bundle, or make it painful for coding agents to read and update your tasks.

**Track (`Trk`)** compiles to a single ~5 MB Rust binary with embedded SQLite (WAL mode), a calm Things 3-inspired dark/light UI, and a built-in **MCP server** (both `stdio` and Streamable HTTP). Your agents and your desktop app share the same SQLite database with atomic transactions and live SSE updates.

> **Language note:** Track's built-in web/desktop UI and default starter columns are currently in Russian (`Бэклог`, `Можно брать в работу`, `В работе`, `Ревью`, `Готово`). All MCP tool names, schemas, CLI flags, and API endpoints are in English; full English UI localization is planned.

## What it does

- **Native macOS desktop app (`Track.app`)** — Cocoa + `WKWebView` via `tao`/`wry`, seamless macOS titlebar, native Finder Drag & Drop and file/folder picker, zero Electron and zero Node.js.
- **Built-in MCP server (`2025-03-26`)** — 15 tools and 2 resources over `trk mcp` (`stdio`) or `POST /mcp` (Streamable HTTP) so Claude Code, Codex, Cursor, and other MCP clients can manage tasks and read attached local file/folder context directly.
- **Rich Markdown & Local Context** — Markdown descriptions and comments with interactive `- [ ]` checklists, plus attaching local files and entire project folders to tasks (without duplicating bytes into SQLite).
- **Local-first SQLite** — single file in `~/Library/Application Support/Track/track.db` (or `--db <path>`), WAL mode with `IMMEDIATE` transactions so `Track.app` and `trk mcp` never race on task keys (`WRK-1`, `LIF-1`, …).
- **Calm, keyboard-first board** — drag-and-drop cards, subtasks, comments, priorities, labels, Board & List views, Focus view, Archive/Logbook, and instant search (`⌘K` / `/`).
- **Self-hostable headless mode** — build with `--no-default-features` or run via Docker on Linux with token authentication (`TRK_TOKEN`).

---

## Installation

### macOS App (Homebrew Cask — recommended on Apple Silicon)

```bash
brew tap OneZee23/tap
brew install --cask track
```

This installs `/Applications/Track.app` and links the `trk` CLI (for `trk mcp` and `trk serve`) into your `PATH`.

### macOS App (GitHub Releases)

Download `Track-<version>-macos-arm64.dmg` (or `.zip`) and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/OneZee23/track/releases).

Verify the checksum before opening:

```bash
shasum -a 256 -c SHA256SUMS.txt --ignore-missing
```

> **First launch (unsigned open-source build):** Track is currently distributed without an Apple Developer ID signature or notarization. On first launch, macOS Gatekeeper may block the app. Open **System Settings → Privacy & Security**, scroll to the Track notice, and click **Open Anyway**.

### Headless CLI / Server only (Homebrew Formula)

If you only want the headless `trk` server & MCP binary (no macOS `.app` bundle):

```bash
brew tap OneZee23/tap
brew install OneZee23/tap/trk
```

> Note: Do not install both the `track` cask and the `trk` formula at the same time — both provide the `trk` binary.

### Build from source

Requires **Rust 1.92+** (`rustup update stable`).

```bash
git clone https://github.com/OneZee23/track.git
cd track

# macOS desktop app bundle (creates Track.app)
./scripts/build-macos-app.sh

# Or headless server + MCP binary (macOS & Linux)
cargo build --locked --release --no-default-features
```

---

## Connecting AI Agents (MCP)

Track exposes **15 MCP tools** (`list_spaces`, `list_columns`, `list_tasks`, `get_task`, `create_task`, `update_task`, `move_task`, `delete_task`, `add_subtask`, `toggle_subtask`, `add_comment`, `add_attachment`, `remove_attachment`, `archive_done_tasks`, `get_board_summary`) and **2 resources** (`trk://board/summary`, `trk://board/tasks`).

### Claude Code

```bash
claude mcp add --scope user trk -- trk mcp
```

### Codex CLI (`~/.codex/config.toml`)

```toml
[mcp_servers.trk]
command = "trk"
args = ["mcp"]
```

### Cursor / Claude Desktop / Generic MCP JSON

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

### Agent Skill

A portable `SKILL.md` teaching coding agents how to use Track cleanly (spaces, column slugs, priority scale, and checklist discipline) is included in [`examples/skills/track/SKILL.md`](examples/skills/track/SKILL.md).

### Streamable HTTP MCP

When running `trk serve`, MCP JSON-RPC 2.0 requests are also accepted at `POST /mcp` (with `Authorization: Bearer <TRK_TOKEN>` when authentication is enabled). `GET /mcp` returns `405 Method Not Allowed`.

---

## Self-Hosting & Docker

Track refuses to bind non-loopback addresses (like `0.0.0.0`) unless `TRK_TOKEN` is set (or `--allow-insecure-no-auth` is passed explicitly). Always terminate HTTPS in front of `trk serve` (Caddy, Nginx, Cloudflare Tunnel, or Tailscale).

```bash
docker build -t track .
docker run -d \
  --name track \
  -p 127.0.0.1:3456:3456 \
  -e TRK_TOKEN="replace-with-a-long-random-token" \
  -v track_data:/data \
  track
```

### CLI Commands

```bash
trk                     # Open native Track.app desktop window (macOS desktop build)
trk serve               # Run HTTP web UI + Streamable HTTP MCP server (default 127.0.0.1:3456)
trk mcp                 # Run stdio MCP server against the local SQLite database
trk --help              # Show all flags and environment variables
```

| Environment Variable | Default | Description |
| --- | --- | --- |
| `TRK_DB` | OS app data dir (`track.db`) | SQLite database file path |
| `TRK_HOST` | `127.0.0.1` | Bind address for `trk serve` / desktop server |
| `TRK_PORT` | `3456` | Port for `trk serve` / desktop server |
| `TRK_TOKEN` | _(unset)_ | Bearer / login token; required for non-loopback binds |
| `TRK_ALLOW_INSECURE_NO_AUTH` | `false` | Opt-in override for unauthenticated non-loopback binds |

---

## Roadmap

- [ ] English UI localization + language switcher
- [ ] Apple Developer ID signing & notarization in Release CI
- [ ] Universal macOS binary (`arm64` + `x86_64`)
- [ ] Keyboard-only card reordering & custom WIP limits

## License

MIT — see [LICENSE](LICENSE).
