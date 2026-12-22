use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

use anyhow::Result;
#[cfg(target_os = "macos")]
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
#[cfg(target_os = "macos")]
use tao::platform::macos::WindowBuilderExtMacOS;
use tao::window::WindowBuilder;
use tokio::sync::broadcast;
use wry::{DragDropEvent, NewWindowResponse, WebViewBuilder};

use crate::api::{build_router, AppState};
use crate::db::Database;

#[derive(Debug)]
enum UserEvent {
    FileDragState(bool),
    FileDrop(Vec<PathBuf>),
    #[cfg(target_os = "macos")]
    ShowWindow,
}

fn open_external_url(url: &str) {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("mailto:"))
    {
        return;
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(trimmed).spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(trimmed).spawn();
}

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

            let local_addr = listener.local_addr().ok();
            let bound_port = local_addr.map(|a| a.port()).unwrap_or(port);
            let local_desktop = local_addr.map(|a| a.ip().is_loopback()).unwrap_or(true);

            let state = AppState {
                db,
                events: events_tx,
                auth_token: token,
                local_desktop,
            };
            let app = build_router(state);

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

    let app_origin = format!("http://127.0.0.1:{}", bound_port);
    let url = format!("{}/", app_origin);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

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

        let show_window_item = MenuItem::with_id("show_window", "Показать Track", true, None);
        let show_window_id = show_window_item.id().clone();
        let window_menu = Submenu::new("Окно", true);
        let _ = window_menu.append_items(&[
            &show_window_item,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::minimize(None),
            &PredefinedMenuItem::maximize(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::close_window(None),
        ]);

        let menu_proxy = proxy.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if event.id == show_window_id {
                let _ = menu_proxy.send_event(UserEvent::ShowWindow);
            }
        })));

        let _ = menu.append_items(&[&app_menu, &edit_menu, &window_menu]);
        menu.init_for_nsapp();
        menu
    };

    let builder = WindowBuilder::new()
        .with_title("Track")
        .with_inner_size(LogicalSize::new(1420.0, 880.0))
        .with_min_inner_size(LogicalSize::new(900.0, 600.0));
    #[cfg(target_os = "macos")]
    let builder = builder
        .with_titlebar_transparent(true)
        .with_fullsize_content_view(true)
        .with_title_hidden(true);
    let window = std::rc::Rc::new(builder.build(&event_loop)?);

    let is_file_drag = Arc::new(AtomicBool::new(false));
    let drag_flag = Arc::clone(&is_file_drag);
    let drag_proxy = proxy.clone();
    let nav_origin = app_origin.clone();

    let webview = WebViewBuilder::new()
        .with_url(&url)
        .with_background_color((28, 30, 35, 255))
        .with_clipboard(true)
        .with_devtools(cfg!(debug_assertions))
        .with_navigation_handler(move |target_url| {
            if target_url.starts_with(&nav_origin) || target_url == "about:blank" {
                true
            } else {
                open_external_url(&target_url);
                false
            }
        })
        .with_new_window_req_handler(|target_url, _features| {
            open_external_url(&target_url);
            NewWindowResponse::Deny
        })
        .with_drag_drop_handler(move |event| match event {
            DragDropEvent::Enter { paths, .. } => {
                if paths.is_empty() {
                    drag_flag.store(false, Ordering::Relaxed);
                    false
                } else {
                    drag_flag.store(true, Ordering::Relaxed);
                    let _ = drag_proxy.send_event(UserEvent::FileDragState(true));
                    true
                }
            }
            DragDropEvent::Over { .. } => drag_flag.load(Ordering::Relaxed),
            DragDropEvent::Drop { paths, .. } => {
                let was_file = drag_flag.swap(false, Ordering::Relaxed);
                if paths.is_empty() {
                    if was_file {
                        let _ = drag_proxy.send_event(UserEvent::FileDragState(false));
                    }
                    false
                } else {
                    let _ = drag_proxy.send_event(UserEvent::FileDragState(false));
                    let _ = drag_proxy.send_event(UserEvent::FileDrop(paths));
                    true
                }
            }
            DragDropEvent::Leave if drag_flag.swap(false, Ordering::Relaxed) => {
                let _ = drag_proxy.send_event(UserEvent::FileDragState(false));
                true
            }
            _ => false,
        });

    #[cfg(target_os = "macos")]
    let webview = {
        let window = std::rc::Rc::downgrade(&window);
        let ipc_url = url.clone();
        webview
            .with_initialization_script("window.__TRK_MACOS__ = true;")
            .with_ipc_handler(move |message| {
                if message.body() != "drag" || message.uri() != ipc_url.as_str() {
                    return;
                }
                if let Some(window) = window.upgrade() {
                    if let Err(error) = window.drag_window() {
                        tracing::warn!("Window drag failed: {}", error);
                    }
                }
            })
    };
    let webview = webview.build(window.as_ref())?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                #[cfg(target_os = "macos")]
                {
                    if window.fullscreen().is_some() {
                        window.set_fullscreen(None);
                    }
                    window.set_visible(false);
                }
                #[cfg(not(target_os = "macos"))]
                {
                    *control_flow = ControlFlow::Exit;
                }
            }
            #[cfg(target_os = "macos")]
            Event::Reopen { .. } | Event::UserEvent(UserEvent::ShowWindow) => {
                if window.is_minimized() {
                    window.set_minimized(false);
                }
                window.set_visible(true);
                window.set_focus();
            }
            Event::UserEvent(UserEvent::FileDragState(active)) => {
                let script = format!(
                    "if (typeof window.__trkSetFileDrag === 'function') window.__trkSetFileDrag({});",
                    if active { "true" } else { "false" }
                );
                let _ = webview.evaluate_script(&script);
            }
            Event::UserEvent(UserEvent::FileDrop(paths)) => {
                let strings: Vec<String> = paths
                    .into_iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                if let Ok(json_paths) = serde_json::to_string(&strings) {
                    let script = format!(
                        "if (typeof window.__trkOnFileDrop === 'function') window.__trkOnFileDrop({});",
                        json_paths
                    );
                    let _ = webview.evaluate_script(&script);
                }
            }
            _ => {}
        }
    });
}
