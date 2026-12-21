# Changelog

All notable changes to **Track (Trk)** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-12-21

### Added
- Native macOS desktop application (`Track.app`) powered by `tao`, `wry`, and `muda` (zero Electron, zero Node.js, ~7 MB binary).
- Original isometric warm-green checkmark brand icon (`assets/icon.svg`, `assets/icon-1024.png`, `assets/AppIcon.icns`).
- Things 3-inspired calm dark and light themes with SF Pro typography and JetBrains Mono for keys, counters, badges, and time-in-column pills.
- Built-in Model Context Protocol (MCP 2025-03-26) server over both `stdio` (`trk mcp`) and Streamable HTTP (`POST /mcp`) with 13 tools and 2 resources.
- Atomic SQLite (`IMMEDIATE`) transactions for cross-process task key allocation and multi-step mutations between `Track.app` and `trk mcp`.
- Security hardening: Origin validation middleware (no wildcard CORS), refusal of unauthenticated non-loopback binds without explicit opt-in, Bearer/cookie-only authentication (no `?token=` query params), 30-day `HttpOnly; SameSite=Lax` cookies with `Secure` under HTTPS proxies, and `405 Method Not Allowed` for `GET /mcp`.
- Automated Rust unit & HTTP integration tests (`cargo test`), GitHub Actions CI/Release workflows, Docker image (`rust:1.92-slim-bookworm`), and Homebrew tap packaging (`OneZee23/homebrew-tap`).
- Portable AI agent skill template in `examples/skills/track/SKILL.md`.
