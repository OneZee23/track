# Contributing to Track (Trk)

Thanks for your interest in contributing to **Track**! Every bug report, localization improvement, packaging fix, and PR is welcome.

## Development setup

- **Rust**: 1.92 or newer (`rustup update stable`)
- **macOS** (for desktop builds): macOS 12.0+ with Xcode Command Line Tools (`xcode-select --install`)
- **Linux / headless**: no GUI dependencies required when building with `--no-default-features`

### Running locally

```bash
# Desktop macOS app (starts local server + opens native WKWebView window)
cargo run

# Headless web + HTTP MCP server (default http://127.0.0.1:3456)
cargo run --no-default-features -- serve --db /tmp/track-dev.db

# Stdio MCP server against an isolated dev DB
cargo run --no-default-features -- mcp --db /tmp/track-dev.db
```

### Quality checks before opening a PR

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo clippy --locked --no-default-features --all-targets -- -D warnings
cargo test --locked --no-default-features
```

### Packaging on macOS

```bash
./scripts/build-macos-app.sh --package
```

This verifies that no host user paths leak into the release binary, builds `Track.app`, checks its code signature, and produces `.zip`, `.dmg`, and `SHA256SUMS.txt` under `dist/`.

## Pull request guidelines

- Keep PRs focused on a single bug fix or feature.
- Add or update unit tests in `src/db.rs`, `src/mcp.rs`, `src/api.rs`, or `src/main.rs` for behavioral changes.
- Never commit `.db`, `.db-wal`, `.db-shm`, `.env`, or personal screenshots containing real tasks.
- Follow the [Code of Conduct](CODE_OF_CONDUCT.md).
