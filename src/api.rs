use std::convert::Infallible;
use std::time::Duration;

use axum::extract::{Path, Query, Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use chrono::Utc;
use futures::stream::Stream;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use crate::db::Database;
use crate::mcp::{handle_mcp_request, JsonRpcRequest};
use crate::models::{
    ArchiveDoneInput, BoardEvent, CreateAttachmentInput, CreateColumnInput, CreateCommentInput,
    CreateSpaceInput, CreateSubtaskInput, CreateTaskInput, MoveTaskInput, SyncEventInput,
    TaskFilter, UpdateColumnInput, UpdateSubtaskInput, UpdateTaskInput,
};
use crate::ui;

const SESSION_COOKIE_MAX_AGE_SECS: u64 = 30 * 24 * 60 * 60; // 30 days

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub events: broadcast::Sender<BoardEvent>,
    pub auth_token: Option<String>,
    pub local_desktop: bool,
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn extract_origin_host(origin: &str) -> Option<&str> {
    let rest = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))?;
    let host_port = rest.strip_suffix('/').unwrap_or(rest);
    if host_port.is_empty()
        || host_port.contains('/')
        || host_port.contains('@')
        || host_port.contains('?')
        || host_port.contains('#')
    {
        return None;
    }
    Some(host_port)
}

fn is_https_request(headers: &HeaderMap) -> bool {
    headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|proto| proto.trim().eq_ignore_ascii_case("https"))
        .unwrap_or(false)
}

/// Reject cross-origin browser requests (`Origin` header present and not matching `Host`).
/// Non-browser clients (CLI, curl, MCP clients) without an `Origin` header are allowed.
async fn validate_origin(req: Request, next: Next) -> Response {
    if let Some(origin_val) = req.headers().get(header::ORIGIN) {
        let allowed = match (
            origin_val.to_str().ok().and_then(extract_origin_host),
            req.headers()
                .get(header::HOST)
                .and_then(|v| v.to_str().ok()),
        ) {
            (Some(origin_host), Some(req_host)) => {
                origin_host.eq_ignore_ascii_case(req_host.trim())
            }
            _ => false,
        };
        if !allowed {
            return api_err(StatusCode::FORBIDDEN, "Cross-origin request rejected");
        }
    }
    next.run(req).await
}

impl AppState {
    pub fn emit(&self, kind: &str, entity_id: Option<String>) {
        let _ = self.events.send(BoardEvent {
            kind: kind.to_string(),
            entity_id,
            timestamp: Utc::now().to_rfc3339(),
        });
    }

    pub fn is_authorized(&self, headers: &HeaderMap) -> bool {
        let Some(ref expected) = self.auth_token else {
            return true;
        };
        if let Some(auth) = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
        {
            if let Some(bearer) = auth.strip_prefix("Bearer ") {
                if constant_time_eq(bearer.trim(), expected) {
                    return true;
                }
            }
        }
        if let Some(cookie) = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()) {
            for part in cookie.split(';') {
                let kv = part.trim();
                if let Some(val) = kv.strip_prefix("trk_token=") {
                    if constant_time_eq(val, expected) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        // UI & PWA assets
        .route("/", get(ui::index_html))
        .route("/assets/app.css", get(ui::app_css))
        .route("/assets/app.js", get(ui::app_js))
        .route("/manifest.json", get(ui::manifest_json))
        .route("/sw.js", get(ui::service_worker_js))
        .route("/icon.svg", get(ui::icon_svg))
        // Auth & health
        .route("/api/health", get(health))
        .route("/api/auth/login", post(auth_login))
        .route("/api/auth/logout", post(auth_logout))
        // Bootstrap & live SSE
        .route("/api/bootstrap", get(get_bootstrap))
        .route("/api/events", get(sse_events))
        .route("/api/summary", get(get_summary))
        // Spaces
        .route("/api/spaces", get(list_spaces).post(create_space))
        .route("/api/spaces/{id}", delete(delete_space))
        // Columns
        .route("/api/columns", get(list_columns).post(create_column))
        .route(
            "/api/columns/{id}",
            patch(update_column).delete(delete_column),
        )
        // Tasks
        .route("/api/tasks", get(list_tasks).post(create_task))
        .route(
            "/api/tasks/{id}",
            get(get_task).patch(update_task).delete(delete_task),
        )
        .route("/api/tasks/{id}/move", post(move_task))
        .route("/api/tasks/{id}/subtasks", post(add_subtask))
        .route("/api/tasks/{id}/comments", post(add_comment))
        .route("/api/tasks/{id}/attachments", post(add_attachment))
        .route("/api/tasks/archive-done", post(archive_done))
        .route("/api/sync/event", post(apply_sync_event))
        // Subtasks
        .route(
            "/api/subtasks/{id}",
            patch(update_subtask).delete(delete_subtask),
        )
        // Local file & folder attachments
        .route("/api/attachments/{id}", delete(delete_attachment))
        .route("/api/attachments/{id}/open", post(open_attachment))
        .route("/api/system/pick-paths", post(pick_local_paths))
        // Streamable HTTP MCP endpoint (POST JSON-RPC 2.0; GET returns 405 per MCP spec)
        .route("/mcp", post(mcp_http_handler).get(mcp_method_not_allowed))
        .layer(middleware::from_fn(validate_origin))
        .with_state(state)
}

fn api_err(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({ "error": msg.into() }))).into_response()
}

fn check_auth(state: &AppState, headers: &HeaderMap) -> Result<(), Response> {
    if state.is_authorized(headers) {
        Ok(())
    } else {
        Err(api_err(
            StatusCode::UNAUTHORIZED,
            "Требуется токен доступа (TRK_TOKEN)",
        ))
    }
}

async fn health(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "track",
        "short": "trk",
        "version": env!("CARGO_PKG_VERSION"),
        "auth_enabled": state.auth_token.is_some()
    }))
}

#[derive(Deserialize)]
struct LoginInput {
    token: String,
}

async fn auth_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<LoginInput>,
) -> impl IntoResponse {
    let Some(ref expected) = state.auth_token else {
        return Json(json!({ "ok": true })).into_response();
    };
    if !constant_time_eq(input.token.trim(), expected) {
        return api_err(StatusCode::UNAUTHORIZED, "Неверный токен доступа");
    }
    let secure_attr = if is_https_request(&headers) {
        "; Secure"
    } else {
        ""
    };
    let cookie = format!(
        "trk_token={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}{}",
        expected, SESSION_COOKIE_MAX_AGE_SECS, secure_attr
    );
    ([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response()
}

async fn auth_logout(headers: HeaderMap) -> impl IntoResponse {
    let secure_attr = if is_https_request(&headers) {
        "; Secure"
    } else {
        ""
    };
    (
        [(
            header::SET_COOKIE,
            format!(
                "trk_token=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}",
                secure_attr
            ),
        )],
        Json(json!({ "ok": true })),
    )
}

#[derive(Deserialize, Default)]
struct BootstrapQuery {
    include_archived: Option<bool>,
}

async fn get_bootstrap(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<BootstrapQuery>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.bootstrap(
        state.auth_token.is_some(),
        state.local_desktop,
        q.include_archived.unwrap_or(false),
    ) {
        Ok(payload) => Json(payload).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize, Default)]
struct SpaceQuery {
    space: Option<String>,
}

async fn sse_events(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, Response> {
    check_auth(&state, &headers)?;
    let rx = state.events.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| match msg {
        Ok(ev) => {
            let data = serde_json::to_string(&ev).unwrap_or_else(|_| "{}".into());
            Some(Ok(Event::default().event("board").data(data)))
        }
        Err(_) => None,
    });
    Ok(Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(20))
            .text("ping"),
    ))
}

async fn get_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<SpaceQuery>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.get_board_summary(q.space) {
        Ok(s) => Json(s).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn list_spaces(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.list_spaces() {
        Ok(v) => Json(v).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn create_space(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateSpaceInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.create_space(input) {
        Ok(space) => {
            state.emit("space.created", Some(space.id.clone()));
            (StatusCode::CREATED, Json(space)).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn delete_space(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.delete_space(&id) {
        Ok(()) => {
            state.emit("space.deleted", Some(id));
            Json(json!({ "ok": true })).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn list_columns(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.list_columns() {
        Ok(v) => Json(v).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn create_column(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateColumnInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.create_column(input) {
        Ok(col) => {
            state.emit("column.created", Some(col.id.clone()));
            (StatusCode::CREATED, Json(col)).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn update_column(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(input): Json<UpdateColumnInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.update_column(&id, input) {
        Ok(col) => {
            state.emit("column.updated", Some(col.id.clone()));
            Json(col).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn delete_column(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.delete_column(&id) {
        Ok(()) => {
            state.emit("column.deleted", Some(id));
            Json(json!({ "ok": true })).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn list_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filter): Query<TaskFilter>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.list_tasks(&filter) {
        Ok(v) => Json(v).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn get_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.get_task_detail(&id) {
        Ok(v) => Json(v).into_response(),
        Err(e) => api_err(StatusCode::NOT_FOUND, e.to_string()),
    }
}

async fn create_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateTaskInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.create_task(input) {
        Ok(detail) => {
            state.emit("task.created", Some(detail.task.id.clone()));
            (StatusCode::CREATED, Json(detail)).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn update_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(input): Json<UpdateTaskInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.update_task(&id, input) {
        Ok(detail) => {
            state.emit("task.updated", Some(detail.task.id.clone()));
            Json(detail).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn move_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(input): Json<MoveTaskInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.move_task(&id, input) {
        Ok(detail) => {
            state.emit("task.moved", Some(detail.task.id.clone()));
            Json(detail).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn apply_sync_event(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<SyncEventInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.apply_sync_event(input) {
        Ok(res) => {
            if res.applied {
                let kind = if res.outcome == "created" {
                    "task.created"
                } else {
                    "task.updated"
                };
                state.emit(kind, res.task.as_ref().map(|t| t.task.id.clone()));
            }
            Json(res).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn delete_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.delete_task(&id) {
        Ok(()) => {
            state.emit("task.deleted", Some(id));
            Json(json!({ "ok": true })).into_response()
        }
        Err(e) => api_err(StatusCode::NOT_FOUND, e.to_string()),
    }
}

async fn add_subtask(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(input): Json<CreateSubtaskInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.add_subtask(&id, input) {
        Ok(st) => {
            state.emit("subtask.created", Some(st.task_id.clone()));
            (StatusCode::CREATED, Json(st)).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn update_subtask(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(input): Json<UpdateSubtaskInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.update_subtask(&id, input) {
        Ok(st) => {
            state.emit("subtask.updated", Some(st.task_id.clone()));
            Json(st).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn delete_subtask(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.delete_subtask(&id) {
        Ok(()) => {
            state.emit("subtask.deleted", Some(id));
            Json(json!({ "ok": true })).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn add_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(input): Json<CreateCommentInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.add_comment(&id, input) {
        Ok(cm) => {
            state.emit("comment.created", Some(cm.task_id.clone()));
            (StatusCode::CREATED, Json(cm)).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn add_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(input): Json<CreateAttachmentInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.add_attachment(&id, input) {
        Ok(att) => {
            state.emit("attachment.created", Some(att.task_id.clone()));
            (StatusCode::CREATED, Json(att)).into_response()
        }
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn delete_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    match state.db.delete_attachment(&id) {
        Ok(()) => {
            state.emit("attachment.deleted", Some(id));
            Json(json!({ "ok": true })).into_response()
        }
        Err(e) => api_err(StatusCode::NOT_FOUND, e.to_string()),
    }
}

#[derive(Deserialize, Default)]
struct OpenAttachmentInput {
    #[serde(default)]
    reveal: bool,
}

async fn open_attachment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    body: Option<Json<OpenAttachmentInput>>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    if !state.local_desktop {
        return api_err(
            StatusCode::FORBIDDEN,
            "Открытие локальных файлов доступно только в настольном приложении Track",
        );
    }
    let att = match state.db.get_attachment(&id) {
        Ok(a) => a,
        Err(e) => return api_err(StatusCode::NOT_FOUND, e.to_string()),
    };
    if !att.exists {
        return api_err(
            StatusCode::NOT_FOUND,
            "Файл или папка не найдены на диске (возможно, перемещены)",
        );
    }

    let reveal = body.map(|b| b.reveal).unwrap_or(false);
    let path = att.path.clone();

    #[cfg(target_os = "macos")]
    let spawn_res = {
        let mut cmd = std::process::Command::new("open");
        if reveal {
            cmd.arg("-R");
        }
        cmd.arg(&path).spawn()
    };

    #[cfg(target_os = "linux")]
    let spawn_res = {
        let target = if reveal {
            std::path::Path::new(&path)
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| std::path::PathBuf::from(&path))
        } else {
            std::path::PathBuf::from(&path)
        };
        std::process::Command::new("xdg-open").arg(target).spawn()
    };

    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let spawn_res: std::io::Result<std::process::Child> = {
        let _ = (reveal, path);
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Unsupported platform",
        ))
    };

    match spawn_res {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => api_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Не удалось открыть: {}", e),
        ),
    }
}

async fn pick_local_paths(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    if !state.local_desktop {
        return api_err(
            StatusCode::FORBIDDEN,
            "Выбор файлов доступен только в настольном приложении Track",
        );
    }

    #[cfg(target_os = "macos")]
    {
        let script = r#"
ObjC.import("AppKit");
const app = $.NSApplication.sharedApplication;
app.setActivationPolicy($.NSApplicationActivationPolicyAccessory);
const panel = $.NSOpenPanel.openPanel;
panel.canChooseFiles = true;
panel.canChooseDirectories = true;
panel.allowsMultipleSelection = true;
panel.resolvesAliases = true;
panel.prompt = $("Прикрепить");
panel.title = $("Выбрать файлы или папки");
app.activateIgnoringOtherApps(true);
const result = panel.runModal;
const paths = [];
if (result === $.NSModalResponseOK) {
  const urls = panel.URLs;
  for (let i = 0; i < urls.count; i++) {
    paths.push(ObjC.unwrap(urls.objectAtIndex(i).path));
  }
}
JSON.stringify(paths);
"#;
        let output = tokio::task::spawn_blocking(move || {
            std::process::Command::new("osascript")
                .args(["-l", "JavaScript", "-e", script])
                .output()
        })
        .await;

        match output {
            Ok(Ok(out)) if out.status.success() => {
                let raw = String::from_utf8_lossy(&out.stdout);
                let paths: Vec<String> = serde_json::from_str(raw.trim()).unwrap_or_default();
                Json(json!({ "paths": paths })).into_response()
            }
            Ok(Ok(out)) => {
                let stderr = String::from_utf8_lossy(&out.stderr);
                api_err(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Не удалось открыть диалог выбора: {}", stderr.trim()),
                )
            }
            Ok(Err(e)) => api_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Ошибка запуска диалога: {}", e),
            ),
            Err(e) => api_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Ошибка потока диалога: {}", e),
            ),
        }
    }

    #[cfg(not(target_os = "macos"))]
    {
        api_err(
            StatusCode::NOT_IMPLEMENTED,
            "Диалог выбора файлов поддерживается на macOS; вставь путь вручную",
        )
    }
}

async fn archive_done(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<ArchiveDoneInput>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }
    let days = input.older_than_days.unwrap_or(0);
    match state.db.archive_done_tasks(days) {
        Ok(count) => {
            state.emit("tasks.archived", None);
            Json(json!({ "archived_count": count })).into_response()
        }
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn mcp_method_not_allowed() -> impl IntoResponse {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        [(header::ALLOW, "POST")],
        Json(json!({
            "error": "Method not allowed. Send MCP JSON-RPC 2.0 requests via POST /mcp."
        })),
    )
}

async fn mcp_http_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    if let Err(r) = check_auth(&state, &headers) {
        return r;
    }

    // Support both single JSON-RPC request and JSON-RPC batch arrays
    if let Some(arr) = payload.as_array() {
        let mut responses = Vec::new();
        for item in arr {
            match serde_json::from_value::<JsonRpcRequest>(item.clone()) {
                Ok(req) => {
                    if let Some(resp) = handle_mcp_request(&state.db, Some(&state.events), req) {
                        responses.push(resp);
                    }
                }
                Err(e) => {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "jsonrpc": "2.0",
                            "id": null,
                            "error": { "code": -32700, "message": e.to_string() }
                        })),
                    )
                        .into_response();
                }
            }
        }
        if responses.is_empty() {
            return StatusCode::ACCEPTED.into_response();
        }
        return Json(responses).into_response();
    }

    match serde_json::from_value::<JsonRpcRequest>(payload) {
        Ok(req) => match handle_mcp_request(&state.db, Some(&state.events), req) {
            Some(resp) => Json(resp).into_response(),
            None => StatusCode::ACCEPTED.into_response(),
        },
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": { "code": -32700, "message": e.to_string() }
            })),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Method;
    use http_body_util::BodyExt;
    use std::path::PathBuf;
    use tower::ServiceExt;
    use uuid::Uuid;

    fn test_router(auth_token: Option<&str>) -> (Router, PathBuf) {
        let path = std::env::temp_dir().join(format!("track-api-test-{}.db", Uuid::new_v4()));
        let db = Database::open(&path).expect("open temp db");
        let (events, _) = broadcast::channel(32);
        let state = AppState {
            db,
            events,
            auth_token: auth_token.map(String::from),
            local_desktop: false,
        };
        (build_router(state), path)
    }

    fn cleanup(path: &PathBuf) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(format!("{}-wal", path.display()));
        let _ = std::fs::remove_file(format!("{}-shm", path.display()));
    }

    async fn body_json(resp: Response) -> Value {
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn health_and_same_origin_vs_cross_origin() {
        let (app, path) = test_router(None);

        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .header(header::HOST, "127.0.0.1:3456")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = body_json(resp).await;
        assert_eq!(body["service"], "track");
        assert_eq!(body["short"], "trk");

        // Cross-origin browser request must be rejected on both API and MCP
        for uri in ["/api/tasks", "/mcp"] {
            let resp = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(Method::POST)
                        .uri(uri)
                        .header(header::HOST, "127.0.0.1:3456")
                        .header(header::ORIGIN, "https://evil.example")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from("{}"))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        }

        // Same-origin request succeeds
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/tasks")
                    .header(header::HOST, "127.0.0.1:3456")
                    .header(header::ORIGIN, "http://127.0.0.1:3456")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        cleanup(&path);
    }

    #[tokio::test]
    async fn auth_blocks_query_token_and_uses_bearer_or_cookie() {
        let (app, path) = test_router(Some("super-secret"));

        // Query string token must be rejected
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/bootstrap?token=super-secret")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // Bearer header works
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/bootstrap")
                    .header(header::AUTHORIZATION, "Bearer super-secret")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        // Login sets cookie with 30-day Max-Age and Secure under HTTPS proxy
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/auth/login")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header("x-forwarded-proto", "https")
                    .body(Body::from(r#"{"token":"super-secret"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let set_cookie = resp
            .headers()
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(set_cookie.contains("HttpOnly"));
        assert!(set_cookie.contains("SameSite=Lax"));
        assert!(set_cookie.contains("Max-Age=2592000"));
        assert!(set_cookie.contains("; Secure"));

        // Cookie authenticates subsequent API call
        let cookie_pair = set_cookie.split(';').next().unwrap();
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/summary")
                    .header(header::COOKIE, cookie_pair)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        cleanup(&path);
    }

    #[tokio::test]
    async fn mcp_http_transport_conformance() {
        let (app, path) = test_router(None);

        // GET /mcp returns 405 with Allow: POST
        let resp = app
            .clone()
            .oneshot(Request::builder().uri("/mcp").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(resp.headers().get(header::ALLOW).unwrap(), "POST");

        // POST /mcp notification returns 202 Accepted
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/mcp")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::ACCEPTED);

        // POST /mcp initialize returns 200 with serverInfo.name == "trk"
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/mcp")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = body_json(resp).await;
        assert_eq!(body["result"]["serverInfo"]["name"], "trk");

        cleanup(&path);
    }

    #[tokio::test]
    async fn attachments_crud_and_desktop_guard() {
        let (app, path) = test_router(None);
        let tmp_dir = std::env::temp_dir().join(format!("track-api-att-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&tmp_dir).unwrap();

        // Add attachment to seeded task WRK-1
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/tasks/WRK-1/attachments")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "path": tmp_dir.display().to_string(),
                            "note": "Workspace folder"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);
        let att = body_json(resp).await;
        let att_id = att["id"].as_str().unwrap().to_string();
        assert_eq!(att["kind"], "dir");
        assert_eq!(att["exists"], true);

        // Open and picker endpoints must return 403 when local_desktop is false
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(format!("/api/attachments/{}/open", att_id))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/system/pick-paths")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        // Delete attachment
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::DELETE)
                    .uri(format!("/api/attachments/{}", att_id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let _ = std::fs::remove_dir_all(&tmp_dir);
        cleanup(&path);
    }
}
