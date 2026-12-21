mod api;
mod db;
#[cfg(feature = "desktop")]
mod desktop;
mod mcp;
mod models;
mod ui;

use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use tokio::sync::broadcast;
use tracing_subscriber::EnvFilter;

use crate::api::{build_router, AppState};
use crate::db::Database;

#[derive(Parser, Debug)]
#[command(
    name = "trk",
    version,
    about = "Track (Trk) — native macOS & self-hosted Kanban board in pure Rust with SQLite and built-in MCP server"
)]
struct Cli {
    /// Path to the local SQLite database file (defaults to ~/Library/Application Support/Track/track.db)
    #[arg(long, env = "TRK_DB", global = true)]
    db: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Open native desktop window (with embedded HTTP/SSE/MCP server)
    #[cfg(feature = "desktop")]
    App {
        /// Host address to bind embedded server
        #[arg(long, env = "TRK_HOST", default_value = "127.0.0.1")]
        host: String,

        /// Port for embedded server + /mcp endpoint
        #[arg(long, env = "TRK_PORT", default_value_t = 3456)]
        port: u16,

        /// Optional bearer token protecting API, UI and /mcp
        #[arg(long, env = "TRK_TOKEN")]
        token: Option<String>,

        /// Explicitly allow binding a non-loopback interface without TRK_TOKEN
        #[arg(long, env = "TRK_ALLOW_INSECURE_NO_AUTH", default_value_t = false)]
        allow_insecure_no_auth: bool,
    },
    /// Run headless HTTP server (Web PWA + REST API + Live SSE + Streamable HTTP MCP at /mcp)
    Serve {
        /// Host address to bind (use 0.0.0.0 with TRK_TOKEN for VPS / LAN / Tailscale)
        #[arg(long, env = "TRK_HOST", default_value = "127.0.0.1")]
        host: String,

        /// Port to listen on
        #[arg(long, env = "TRK_PORT", default_value_t = 3456)]
        port: u16,

        /// Bearer token protecting API, UI and /mcp (required for non-loopback binds unless --allow-insecure-no-auth)
        #[arg(long, env = "TRK_TOKEN")]
        token: Option<String>,

        /// Explicitly allow binding a non-loopback interface without TRK_TOKEN
        #[arg(long, env = "TRK_ALLOW_INSECURE_NO_AUTH", default_value_t = false)]
        allow_insecure_no_auth: bool,
    },
    /// Run MCP server over stdin/stdout directly against the SQLite database (works with any AI agent)
    Mcp,
    /// Print ready-to-use MCP setup commands & JSON snippets for Claude Code, Codex, Antigravity, and T3 Code
    SetupMcp {
        /// Port used when connecting via live HTTP MCP
        #[arg(long, env = "TRK_PORT", default_value_t = 3456)]
        port: u16,
    },
}

fn is_loopback_host(host: &str) -> bool {
    let trimmed = host.trim().trim_matches(['[', ']']);
    if trimmed.eq_ignore_ascii_case("localhost") {
        return true;
    }
    trimmed
        .parse::<std::net::IpAddr>()
        .map(|ip| ip.is_loopback())
        .unwrap_or(false)
}

fn validate_bind_security(
    host: &str,
    token: &Option<String>,
    allow_insecure_no_auth: bool,
) -> Result<()> {
    let has_token = token
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    if !is_loopback_host(host) && !has_token && !allow_insecure_no_auth {
        anyhow::bail!(
            "Refusing to bind non-loopback host '{}' without authentication. Set TRK_TOKEN (or pass --token), bind 127.0.0.1, or pass --allow-insecure-no-auth.",
            host
        );
    }
    Ok(())
}

fn normalize_token(token: Option<String>) -> Option<String> {
    token
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn resolve_db_path(explicit: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(p) = explicit {
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        return Ok(p);
    }

    let chosen = default_app_data_db_path().unwrap_or_else(|| PathBuf::from("./track.db"));

    if let Some(parent) = chosen.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    Ok(chosen)
}

fn default_app_data_db_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let mut path = PathBuf::from(home);
    #[cfg(target_os = "macos")]
    {
        path.push("Library");
        path.push("Application Support");
        path.push("Track");
    }
    #[cfg(not(target_os = "macos"))]
    {
        path.push(".local");
        path.push("share");
        path.push("track");
    }
    path.push("track.db");
    Some(path)
}

fn default_server_opts() -> (String, u16, Option<String>, bool) {
    let allow_insecure = std::env::var("TRK_ALLOW_INSECURE_NO_AUTH")
        .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false);
    (
        std::env::var("TRK_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
        std::env::var("TRK_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3456),
        normalize_token(std::env::var("TRK_TOKEN").ok()),
        allow_insecure,
    )
}

fn init_logging() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
}

fn print_setup_mcp(db_path: &std::path::Path, port: u16) {
    let http_url = format!("http://127.0.0.1:{}/mcp", port);
    println!("Track (Trk) — AI Agent MCP Setup");
    println!("Database: {}\n", db_path.display());

    println!("1) Claude Code (stdio — works even when Track.app is closed):");
    println!("   claude mcp add trk -- trk mcp");
    println!("   # or live HTTP while Track.app / trk serve is open:");
    println!("   claude mcp add --transport http trk {}\n", http_url);

    println!("2) Codex CLI:");
    println!("   codex mcp add trk -- trk mcp");
    println!("   # or live HTTP:");
    println!("   codex mcp add trk --url {}\n", http_url);

    println!("3) Antigravity / T3 Code / Cursor / any MCP JSON config (stdio):");
    println!(
        r#"   {{
     "mcpServers": {{
       "trk": {{
         "command": "trk",
         "args": ["mcp"]
       }}
     }}
   }}"#
    );
    println!("\n   Or Streamable HTTP (live instant UI sync):");
    println!(
        r#"   {{
     "mcpServers": {{
       "trk": {{
         "url": "{}"
       }}
     }}
   }}"#,
        http_url
    );
}

fn run_serve(
    db_path: PathBuf,
    host: String,
    port: u16,
    token: Option<String>,
    allow_insecure_no_auth: bool,
) -> Result<()> {
    let token = normalize_token(token);
    validate_bind_security(&host, &token, allow_insecure_no_auth)?;
    init_logging();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    rt.block_on(async move {
        let db = Database::open(&db_path)?;
        let (events_tx, _) = broadcast::channel(128);
        let auth_enabled = token.is_some();

        let state = AppState {
            db,
            events: events_tx,
            auth_token: token,
            local_desktop: false,
        };

        let app = build_router(state);
        let addr: SocketAddr = format!("{}:{}", host, port).parse()?;

        tracing::info!("Track (Trk) running on http://{}", addr);
        tracing::info!("  Database : {}", db_path.display());
        tracing::info!("  MCP HTTP : http://{}/mcp", addr);
        tracing::info!(
            "  Auth     : {}",
            if auth_enabled {
                "enabled (TRK_TOKEN)"
            } else {
                "disabled (loopback / insecure opt-in)"
            }
        );

        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app).await?;
        Ok(())
    })
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let db_path = resolve_db_path(cli.db)?;

    match cli.command {
        Some(Command::Mcp) => {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()?;
            rt.block_on(async move {
                let db = Database::open(&db_path)?;
                mcp::run_stdio_mcp(db).await
            })?;
        }
        Some(Command::SetupMcp { port }) => {
            print_setup_mcp(&db_path, port);
        }
        Some(Command::Serve {
            host,
            port,
            token,
            allow_insecure_no_auth,
        }) => {
            run_serve(db_path, host, port, token, allow_insecure_no_auth)?;
        }
        #[cfg(feature = "desktop")]
        Some(Command::App {
            host,
            port,
            token,
            allow_insecure_no_auth,
        }) => {
            let token = normalize_token(token);
            validate_bind_security(&host, &token, allow_insecure_no_auth)?;
            init_logging();
            tracing::info!("Opening Track desktop app (DB: {})", db_path.display());
            let db = Database::open(&db_path)?;
            desktop::run_native_app(db, host, port, token)?;
        }
        None => {
            let (host, port, token, allow_insecure_no_auth) = default_server_opts();
            #[cfg(feature = "desktop")]
            {
                validate_bind_security(&host, &token, allow_insecure_no_auth)?;
                init_logging();
                tracing::info!("Opening Track desktop app (DB: {})", db_path.display());
                let db = Database::open(&db_path)?;
                desktop::run_native_app(db, host, port, token)?;
            }
            #[cfg(not(feature = "desktop"))]
            {
                run_serve(db_path, host, port, token, allow_insecure_no_auth)?;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_hosts_allowed_without_token() {
        assert!(validate_bind_security("127.0.0.1", &None, false).is_ok());
        assert!(validate_bind_security("::1", &None, false).is_ok());
        assert!(validate_bind_security("localhost", &None, false).is_ok());
    }

    #[test]
    fn non_loopback_host_requires_token_or_opt_in() {
        assert!(validate_bind_security("0.0.0.0", &None, false).is_err());
        assert!(validate_bind_security("0.0.0.0", &Some("   ".into()), false).is_err());
        assert!(validate_bind_security("0.0.0.0", &Some("secret".into()), false).is_ok());
        assert!(validate_bind_security("0.0.0.0", &None, true).is_ok());
    }
}
