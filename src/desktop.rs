use std::net::SocketAddr;
use std::sync::mpsc;

use anyhow::Result;
use muda::{Menu, PredefinedMenuItem, Submenu};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use tokio::sync::broadcast;
use wry::WebViewBuilder;

use crate::api::{build_router, AppState};
use crate::db::Database;

pub fn run_native_app(db: Database, host: String, port: u16, token: Option<String>) -> Result<()> {
    let (ready_tx, ready_rx) = mpsc::channel::<Result<u16, String>>();

    // Spawn embedded Axum HTTP + SSE + MCP server in background thread
    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                let _ = ready_tx.send(Err(e.to_string()));
                return;
            }
        };

        rt.block_on(async move {
            let (events_tx, _) = broadcast::channel(128);
            let state = AppState {
                db,
                events: events_tx,
                auth_token: token,
            };
            let app = build_router(state);

            // Try requested port first, fallback to ephemeral port if busy
            let primary: SocketAddr = format!("{}:{}", host, port)
                .parse()
                .unwrap_or_else(|_| SocketAddr::from(([127, 0, 0, 1], 3456)));

            let listener = match tokio::net::TcpListener::bind(primary).await {
                Ok(l) => l,
                Err(_) => match tokio::net::TcpListener::bind("127.0.0.1:0").await {
                    Ok(l) => l,
                    Err(e) => {
                        let _ = ready_tx.send(Err(e.to_string()));
                        return;
                    }
                },
            };

            let bound_port = listener.local_addr().map(|a| a.port()).unwrap_or(port);
            tracing::info!(
                "Track (Trk) server listening on http://127.0.0.1:{}",
                bound_port
            );
            tracing::info!("MCP endpoint ready at http://127.0.0.1:{}/mcp", bound_port);
            let _ = ready_tx.send(Ok(bound_port));

            if let Err(e) = axum::serve(listener, app).await {
                tracing::error!("Server error: {}", e);
            }
        });
    });

    let bound_port = ready_rx
        .recv()
        .map_err(|_| anyhow::anyhow!("Server thread exited unexpectedly"))?
        .map_err(|e| anyhow::anyhow!("Failed to start embedded server: {}", e))?;

    let url = format!("http://127.0.0.1:{}/", bound_port);

    let event_loop = EventLoop::new();

    // Standard macOS menu bar so Cmd+C / Cmd+V / Cmd+A / Cmd+Z / Cmd+Q work natively
    #[cfg(target_os = "macos")]
    let _menu = {
        let menu = Menu::new();
        let app_menu = Submenu::new("Track", true);
        let _ = app_menu.append_items(&[
            &PredefinedMenuItem::about(None, None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(None),
        ]);

        let edit_menu = Submenu::new("Правка", true);
        let _ = edit_menu.append_items(&[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ]);

        let window_menu = Submenu::new("Окно", true);
        let _ = window_menu.append_items(&[
            &PredefinedMenuItem::minimize(None),
            &PredefinedMenuItem::maximize(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::close_window(None),
        ]);

        let _ = menu.append_items(&[&app_menu, &edit_menu, &window_menu]);
        menu.init_for_nsapp();
        menu
    };

    let window = WindowBuilder::new()
        .with_title("Track")
        .with_inner_size(LogicalSize::new(1420.0, 880.0))
        .with_min_inner_size(LogicalSize::new(900.0, 600.0))
        .build(&event_loop)?;

    let _webview = WebViewBuilder::new()
        .with_url(&url)
        .with_background_color((34, 37, 42, 255))
        .with_clipboard(true)
        .with_devtools(cfg!(debug_assertions))
        .build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}
