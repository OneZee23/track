use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::broadcast;

use crate::db::Database;
use crate::models::{
    BoardEvent, CreateAttachmentInput, CreateCommentInput, CreateSubtaskInput, CreateTaskInput,
    MoveTaskInput, SyncEventInput, TaskFilter, UpdateSubtaskInput, UpdateTaskInput,
};

#[derive(Debug, Deserialize)]
pub struct JsonRpcRequest {
    #[allow(dead_code)]
    pub jsonrpc: Option<String>,
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcError {
    pub code: i64,
    pub message: String,
}

impl JsonRpcResponse {
    fn ok(id: Option<Value>, result: Value) -> Self {
        Self {
            jsonrpc: "2.0",
            id,
            result: Some(result),
            error: None,
        }
    }

    fn err(id: Option<Value>, code: i64, message: impl Into<String>) -> Self {
        Self {
            jsonrpc: "2.0",
            id,
            result: None,
            error: Some(JsonRpcError {
                code,
                message: message.into(),
            }),
        }
    }
}

pub fn handle_mcp_request(
    db: &Database,
    events: Option<&broadcast::Sender<BoardEvent>>,
    req: JsonRpcRequest,
) -> Option<JsonRpcResponse> {
    // JSON-RPC 2.0 notifications omit `id` (or use `notifications/*`) and MUST NOT return a response
    let is_notification = req.id.is_none() || req.method.starts_with("notifications/");
    if req.method.starts_with("notifications/") {
        return None;
    }

    let response = match req.method.as_str() {
        "initialize" => Some(JsonRpcResponse::ok(
            req.id,
            json!({
                "protocolVersion": "2025-03-26",
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false }
                },
                "serverInfo": {
                    "name": "trk",
                    "version": env!("CARGO_PKG_VERSION")
                },
                "instructions": "Track (Trk) — local-first personal Kanban board for life (LIF) and work (WRK). Columns: backlog, ready, in_progress, review, testing, done. Descriptions support Markdown and tasks can include linked local files and folders (`attachments`) for deep context — inspect them via get_task when working on a task, and attach relevant files/folders with add_attachment. Always check get_board_summary or list_tasks before creating duplicates."
            }),
        )),
        "ping" => Some(JsonRpcResponse::ok(req.id, json!({}))),
        "tools/list" => Some(JsonRpcResponse::ok(
            req.id,
            json!({ "tools": tool_definitions() }),
        )),
        "tools/call" => {
            let name = req
                .params
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let args = req
                .params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));

            match execute_tool(db, events, name, args) {
                Ok(val) => {
                    let text =
                        serde_json::to_string_pretty(&val).unwrap_or_else(|_| val.to_string());
                    Some(JsonRpcResponse::ok(
                        req.id,
                        json!({
                            "content": [{ "type": "text", "text": text }],
                            "isError": false
                        }),
                    ))
                }
                Err(err) => Some(JsonRpcResponse::ok(
                    req.id,
                    json!({
                        "content": [{ "type": "text", "text": format!("Error: {}", err) }],
                        "isError": true
                    }),
                )),
            }
        }
        "resources/list" => Some(JsonRpcResponse::ok(
            req.id,
            json!({
                "resources": [
                    {
                        "uri": "trk://board/summary",
                        "name": "Board Summary",
                        "description": "Current active tasks digest across all workflow columns, aging and high-priority items",
                        "mimeType": "application/json"
                    },
                    {
                        "uri": "trk://spaces",
                        "name": "Spaces",
                        "description": "All configured spaces (e.g. WRK, LIF) and workflow columns",
                        "mimeType": "application/json"
                    }
                ]
            }),
        )),
        "resources/read" => {
            let uri = req.params.get("uri").and_then(|v| v.as_str()).unwrap_or("");
            let content = match uri {
                "trk://board/summary" => db
                    .get_board_summary(None)
                    .and_then(|s| Ok(serde_json::to_string_pretty(&s)?)),
                "trk://spaces" => (|| {
                    let spaces = db.list_spaces()?;
                    let columns = db.list_columns()?;
                    Ok(serde_json::to_string_pretty(&json!({
                        "spaces": spaces,
                        "columns": columns
                    }))?)
                })(),
                _ => Err(anyhow::anyhow!("Unknown resource URI: {}", uri)),
            };
            match content {
                Ok(text) => Some(JsonRpcResponse::ok(
                    req.id,
                    json!({
                        "contents": [{
                            "uri": uri,
                            "mimeType": "application/json",
                            "text": text
                        }]
                    }),
                )),
                Err(e) => Some(JsonRpcResponse::err(req.id, -32602, e.to_string())),
            }
        }
        _ => Some(JsonRpcResponse::err(
            req.id,
            -32601,
            format!("Method not found: {}", req.method),
        )),
    };

    if is_notification {
        None
    } else {
        response
    }
}

fn emit(events: Option<&broadcast::Sender<BoardEvent>>, kind: &str, entity_id: Option<String>) {
    if let Some(tx) = events {
        let _ = tx.send(BoardEvent {
            kind: kind.to_string(),
            entity_id,
            timestamp: Utc::now().to_rfc3339(),
        });
    }
}

fn execute_tool(
    db: &Database,
    events: Option<&broadcast::Sender<BoardEvent>>,
    name: &str,
    args: Value,
) -> anyhow::Result<Value> {
    match name {
        "list_spaces" => Ok(serde_json::to_value(db.list_spaces()?)?),
        "list_columns" => Ok(serde_json::to_value(db.list_columns()?)?),
        "list_tasks" => {
            let filter: TaskFilter = serde_json::from_value(args).unwrap_or_default();
            Ok(serde_json::to_value(db.list_tasks(&filter)?)?)
        }
        "get_task" => {
            let id_or_key = args
                .get("task")
                .or_else(|| args.get("key"))
                .or_else(|| args.get("id"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    anyhow::anyhow!("Missing required field 'task' (key like WRK-1 or UUID)")
                })?;
            Ok(serde_json::to_value(db.get_task_detail(id_or_key)?)?)
        }
        "create_task" => {
            let mut input: CreateTaskInput = serde_json::from_value(args)?;
            if input.source.is_none() {
                input.source = Some("mcp".into());
            }
            let detail = db.create_task(input)?;
            emit(events, "task.created", Some(detail.task.id.clone()));
            Ok(serde_json::to_value(detail)?)
        }
        "update_task" => {
            let id_or_key = args
                .get("task")
                .or_else(|| args.get("key"))
                .or_else(|| args.get("id"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'task'"))?
                .to_string();
            let mut input: UpdateTaskInput = serde_json::from_value(args)?;
            if input.actor.is_none() {
                input.actor = Some("mcp".into());
            }
            let detail = db.update_task(&id_or_key, input)?;
            emit(events, "task.updated", Some(detail.task.id.clone()));
            Ok(serde_json::to_value(detail)?)
        }
        "move_task" => {
            let id_or_key = args
                .get("task")
                .or_else(|| args.get("key"))
                .or_else(|| args.get("id"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'task'"))?
                .to_string();
            let mut input: MoveTaskInput = serde_json::from_value(args)?;
            if input.actor.is_none() {
                input.actor = Some("mcp".into());
            }
            let detail = db.move_task(&id_or_key, input)?;
            emit(events, "task.moved", Some(detail.task.id.clone()));
            Ok(serde_json::to_value(detail)?)
        }
        "delete_task" => {
            let id_or_key = args
                .get("task")
                .or_else(|| args.get("key"))
                .or_else(|| args.get("id"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'task'"))?;
            db.delete_task(id_or_key)?;
            emit(events, "task.deleted", Some(id_or_key.to_string()));
            Ok(json!({ "deleted": id_or_key }))
        }
        "add_subtask" => {
            let id_or_key = args
                .get("task")
                .or_else(|| args.get("key"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'task'"))?;
            let title = args
                .get("title")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'title'"))?;
            let st = db.add_subtask(
                id_or_key,
                CreateSubtaskInput {
                    title: title.to_string(),
                },
            )?;
            emit(events, "subtask.created", Some(st.task_id.clone()));
            Ok(serde_json::to_value(st)?)
        }
        "toggle_subtask" => {
            let subtask_id = args
                .get("subtask_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'subtask_id'"))?;
            let done = args
                .get("done")
                .and_then(|v| v.as_bool())
                .ok_or_else(|| anyhow::anyhow!("Missing required boolean 'done'"))?;
            let st = db.update_subtask(
                subtask_id,
                UpdateSubtaskInput {
                    title: None,
                    done: Some(done),
                },
            )?;
            emit(events, "subtask.updated", Some(st.task_id.clone()));
            Ok(serde_json::to_value(st)?)
        }
        "add_comment" => {
            let id_or_key = args
                .get("task")
                .or_else(|| args.get("key"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'task'"))?;
            let body = args
                .get("body")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'body'"))?;
            let author = args
                .get("author")
                .and_then(|v| v.as_str())
                .unwrap_or("mcp")
                .to_string();
            let cm = db.add_comment(
                id_or_key,
                CreateCommentInput {
                    body: body.to_string(),
                    author: Some(author),
                },
            )?;
            emit(events, "comment.created", Some(cm.task_id.clone()));
            Ok(serde_json::to_value(cm)?)
        }
        "add_attachment" => {
            let id_or_key = args
                .get("task")
                .or_else(|| args.get("key"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'task'"))?;
            let path = args
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'path'"))?;
            let name = args
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let note = args
                .get("note")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let att = db.add_attachment(
                id_or_key,
                CreateAttachmentInput {
                    path: path.to_string(),
                    name,
                    note,
                },
            )?;
            emit(events, "attachment.created", Some(att.task_id.clone()));
            Ok(serde_json::to_value(att)?)
        }
        "remove_attachment" => {
            let attachment_id = args
                .get("attachment_id")
                .or_else(|| args.get("id"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing required field 'attachment_id'"))?;
            db.delete_attachment(attachment_id)?;
            emit(
                events,
                "attachment.deleted",
                Some(attachment_id.to_string()),
            );
            Ok(json!({ "deleted": attachment_id }))
        }
        "archive_done_tasks" => {
            let days = args
                .get("older_than_days")
                .and_then(|v| v.as_i64())
                .unwrap_or(7);
            let archived_count = db.archive_done_tasks(days)?;
            emit(events, "tasks.archived", None);
            Ok(json!({ "archived_count": archived_count, "older_than_days": days }))
        }
        "get_board_summary" => {
            let space = args
                .get("space")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            Ok(serde_json::to_value(db.get_board_summary(space)?)?)
        }
        "apply_sync_event" => {
            let input: SyncEventInput = serde_json::from_value(args)?;
            let res = db.apply_sync_event(input)?;
            if res.applied {
                let kind = if res.outcome == "created" {
                    "task.created"
                } else {
                    "task.updated"
                };
                emit(events, kind, res.task.as_ref().map(|t| t.task.id.clone()));
            }
            Ok(serde_json::to_value(res)?)
        }
        other => Err(anyhow::anyhow!("Unknown tool: {}", other)),
    }
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "list_spaces",
            "description": "List all Kanban spaces/projects (e.g. WRK for work, LIF for life).",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "list_columns",
            "description": "List all workflow status columns in order (default: backlog, ready, in_progress, review, testing, done).",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "list_tasks",
            "description": "Query tasks with optional filters by space, status, priority, label, search query, or due_before.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "space": { "type": "string", "description": "Space key (WRK, LIF), name, or UUID" },
                    "status": { "type": "string", "description": "Column slug (backlog, ready, in_progress, review, testing, done) or name" },
                    "priority": { "type": "integer", "description": "0=none, 1=urgent, 2=high, 3=medium, 4=low" },
                    "label": { "type": "string", "description": "Exact label tag" },
                    "search": { "type": "string", "description": "Substring search in title, description, key, labels" },
                    "due_before": { "type": "string", "description": "ISO date YYYY-MM-DD" },
                    "include_archived": { "type": "boolean", "description": "Include archived tasks (default false)" }
                }
            }
        },
        {
            "name": "get_task",
            "description": "Get full task details including markdown description, linked local files/folders (attachments), subtasks checklist, and comment/activity history.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string", "description": "Task key (e.g. WRK-1, LIF-3) or UUID" }
                },
                "required": ["task"]
            }
        },
        {
            "name": "create_task",
            "description": "Create a new task in a space (default WRK) and status column (default backlog). Supports markdown description, checklist subtasks, and linked local files/folders.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string", "description": "Clear, actionable task title" },
                    "space": { "type": "string", "description": "Space key (WRK or LIF) or name" },
                    "status": { "type": "string", "description": "Column slug: backlog | ready | in_progress | review | testing | done" },
                    "description": { "type": "string", "description": "Markdown description and context" },
                    "priority": { "type": "integer", "description": "0=none, 1=urgent, 2=high, 3=medium, 4=low" },
                    "labels": { "type": "array", "items": { "type": "string" } },
                    "due_date": { "type": "string", "description": "YYYY-MM-DD" },
                    "estimate": { "type": "string", "description": "XS, S, M, L, XL or hours" },
                    "subtasks": { "type": "array", "items": { "type": "string" }, "description": "Initial checklist items" },
                    "attachments": {
                        "type": "array",
                        "description": "Optional local files or folders linked to this task for deep context",
                        "items": {
                            "type": "object",
                            "properties": {
                                "path": { "type": "string", "description": "Absolute or ~/ local file or folder path" },
                                "name": { "type": "string", "description": "Optional display label" },
                                "note": { "type": "string", "description": "Optional context note" }
                            },
                            "required": ["path"]
                        }
                    },
                    "source": { "type": "string", "description": "Agent name (e.g. claude, codex, voice-bot)" }
                },
                "required": ["title"]
            }
        },
        {
            "name": "update_task",
            "description": "Update task fields (title, description, priority, labels, due_date, estimate, space, status, archived, manual_status_lock). Supports optional expected_revision for optimistic locking.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string", "description": "Task key (e.g. WRK-1) or UUID" },
                    "title": { "type": "string" },
                    "description": { "type": "string" },
                    "space": { "type": "string" },
                    "status": { "type": "string" },
                    "priority": { "type": "integer" },
                    "labels": { "type": "array", "items": { "type": "string" } },
                    "due_date": { "type": ["string", "null"] },
                    "estimate": { "type": ["string", "null"] },
                    "archived": { "type": "boolean" },
                    "expected_revision": { "type": "integer", "description": "Optional optimistic lock revision" },
                    "manual_status_lock": { "type": "boolean", "description": "Pin/unpin status against automated sync moves" }
                },
                "required": ["task"]
            }
        },
        {
            "name": "move_task",
            "description": "Move a task to another workflow column (backlog -> ready -> in_progress -> review -> testing -> done) with an optional note and expected_revision check.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string", "description": "Task key (e.g. WRK-1) or UUID" },
                    "status": { "type": "string", "description": "Target column slug or name" },
                    "expected_revision": { "type": "integer", "description": "Optional optimistic lock revision" },
                    "comment": { "type": "string", "description": "Optional note recorded on the task" },
                    "actor": { "type": "string", "description": "Who moved it (default mcp)" }
                },
                "required": ["task", "status"]
            }
        },
        {
            "name": "delete_task",
            "description": "Permanently delete a task by key or UUID.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string" }
                },
                "required": ["task"]
            }
        },
        {
            "name": "add_subtask",
            "description": "Add a checklist item to an existing task.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string", "description": "Task key or UUID" },
                    "title": { "type": "string" }
                },
                "required": ["task", "title"]
            }
        },
        {
            "name": "toggle_subtask",
            "description": "Mark a checklist subtask as done or undone.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "subtask_id": { "type": "string" },
                    "done": { "type": "boolean" }
                },
                "required": ["subtask_id", "done"]
            }
        },
        {
            "name": "add_comment",
            "description": "Add a comment or progress note to a task (supports Markdown).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string", "description": "Task key or UUID" },
                    "body": { "type": "string" },
                    "author": { "type": "string", "description": "Author name (default mcp)" }
                },
                "required": ["task", "body"]
            }
        },
        {
            "name": "add_attachment",
            "description": "Link a local file or folder on disk to a task so deep context stays attached for both the user and AI agents.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "task": { "type": "string", "description": "Task key (e.g. WRK-1) or UUID" },
                    "path": { "type": "string", "description": "Absolute or ~/ path to a local file or folder" },
                    "name": { "type": "string", "description": "Optional custom label (defaults to file or folder name)" },
                    "note": { "type": "string", "description": "Optional short note describing why this file/folder matters" }
                },
                "required": ["task", "path"]
            }
        },
        {
            "name": "remove_attachment",
            "description": "Detach a linked local file or folder from a task (does not delete anything on disk).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "attachment_id": { "type": "string", "description": "Attachment UUID from get_task" }
                },
                "required": ["attachment_id"]
            }
        },
        {
            "name": "archive_done_tasks",
            "description": "Archive completed tasks in the Done column older than N days (default 7, or 0 for all done tasks).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "older_than_days": { "type": "integer", "description": "Days since completion (default 7)" }
                }
            }
        },
        {
            "name": "get_board_summary",
            "description": "Get an executive summary of the board: counts per column, overdue tasks, urgent/high priority tasks, current WIP (in_progress), and ready-to-pick queue.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "space": { "type": "string", "description": "Optional space filter (WRK, LIF)" }
                }
            }
        },
        {
            "name": "apply_sync_event",
            "description": "Idempotent, revision-safe ambient sync mutation for background automation. Deduplicates by operation_id, resolves tasks by key or external link, respects manual_status_lock and archived tasks, and optionally creates a new task.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "operation_id": { "type": "string", "description": "Deterministic idempotency key for this sync event" },
                    "task": { "type": "string", "description": "Optional task key (WRK-1) or UUID" },
                    "status": { "type": "string", "description": "Optional target column slug" },
                    "comment": { "type": "string", "description": "Optional concise progress note" },
                    "expected_revision": { "type": "integer", "description": "Optional optimistic lock revision" },
                    "actor": { "type": "string", "description": "Automation actor name (default track-sync)" },
                    "link": {
                        "type": "object",
                        "description": "Optional external entity link (t3_thread, pr, issue, incident, url) used to resolve or attach to the task",
                        "properties": {
                            "kind": { "type": "string" },
                            "external_id": { "type": "string" },
                            "label": { "type": "string" },
                            "segment": { "type": "string" }
                        },
                        "required": ["kind", "external_id"]
                    },
                    "create": {
                        "type": "object",
                        "description": "Optional CreateTaskInput payload used only if no existing task matched by key or link",
                        "properties": {
                            "title": { "type": "string" },
                            "space": { "type": "string" },
                            "status": { "type": "string" },
                            "description": { "type": "string" },
                            "priority": { "type": "integer" },
                            "labels": { "type": "array", "items": { "type": "string" } },
                            "due_date": { "type": "string" },
                            "estimate": { "type": "string" }
                        },
                        "required": ["title"]
                    }
                },
                "required": ["operation_id"]
            }
        }
    ])
}

/// Run MCP server over stdin/stdout (for Claude Code / Codex / Cursor local stdio integration).
pub async fn run_stdio_mcp(db: Database) -> anyhow::Result<()> {
    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    let mut lines = BufReader::new(stdin).lines();

    while let Some(line) = lines.next_line().await? {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<JsonRpcRequest>(trimmed) {
            Ok(req) => handle_mcp_request(&db, None, req),
            Err(e) => Some(JsonRpcResponse::err(
                None,
                -32700,
                format!("Parse error: {}", e),
            )),
        };
        if let Some(r) = resp {
            let mut out = serde_json::to_string(&r)?;
            out.push('\n');
            stdout.write_all(out.as_bytes()).await?;
            stdout.flush().await?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use uuid::Uuid;

    fn temp_db() -> (Database, PathBuf) {
        let path = std::env::temp_dir().join(format!("track-mcp-test-{}.db", Uuid::new_v4()));
        let db = Database::open(&path).expect("open temp db");
        (db, path)
    }

    fn cleanup(path: &PathBuf) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(format!("{}-wal", path.display()));
        let _ = std::fs::remove_file(format!("{}-shm", path.display()));
    }

    fn rpc(id: Option<Value>, method: &str, params: Value) -> JsonRpcRequest {
        JsonRpcRequest {
            jsonrpc: Some("2.0".to_string()),
            id,
            method: method.to_string(),
            params,
        }
    }

    #[test]
    fn initialize_and_lists_match_spec() {
        let (db, path) = temp_db();

        let init = handle_mcp_request(&db, None, rpc(Some(json!(1)), "initialize", json!({})))
            .expect("initialize must respond");
        let res = init.result.expect("initialize result");
        assert_eq!(res["protocolVersion"], "2025-03-26");
        assert_eq!(res["serverInfo"]["name"], "trk");

        let tools = handle_mcp_request(&db, None, rpc(Some(json!(2)), "tools/list", json!({})))
            .expect("tools/list must respond");
        let tool_arr = tools.result.unwrap()["tools"].as_array().unwrap().clone();
        assert_eq!(tool_arr.len(), 16);

        let resources =
            handle_mcp_request(&db, None, rpc(Some(json!(3)), "resources/list", json!({})))
                .expect("resources/list must respond");
        let res_arr = resources.result.unwrap()["resources"]
            .as_array()
            .unwrap()
            .clone();
        assert_eq!(res_arr.len(), 2);

        cleanup(&path);
    }

    #[test]
    fn notifications_never_return_a_response() {
        let (db, path) = temp_db();

        // Standard initialized notification (no id)
        assert!(
            handle_mcp_request(&db, None, rpc(None, "notifications/initialized", json!({})))
                .is_none()
        );

        // Any method without an id is a JSON-RPC notification and must stay silent
        assert!(handle_mcp_request(&db, None, rpc(None, "ping", json!({}))).is_none());
        assert!(handle_mcp_request(&db, None, rpc(None, "tools/list", json!({}))).is_none());
        assert!(handle_mcp_request(&db, None, rpc(None, "unknown/method", json!({}))).is_none());

        // notifications/* prefix stays silent even if an id were somehow passed
        assert!(handle_mcp_request(
            &db,
            None,
            rpc(Some(json!(99)), "notifications/cancelled", json!({}))
        )
        .is_none());

        cleanup(&path);
    }

    #[test]
    fn unknown_method_returns_32601_and_tool_lifecycle_works() {
        let (db, path) = temp_db();

        let unknown = handle_mcp_request(
            &db,
            None,
            rpc(Some(json!(1)), "nonexistent/method", json!({})),
        )
        .expect("unknown method with id must respond");
        assert_eq!(unknown.error.as_ref().unwrap().code, -32601);

        let created = handle_mcp_request(
            &db,
            None,
            rpc(
                Some(json!(2)),
                "tools/call",
                json!({
                    "name": "create_task",
                    "arguments": {
                        "title": "Ship v0.3.0",
                        "space": "WRK",
                        "priority": 3,
                        "labels": ["release"]
                    }
                }),
            ),
        )
        .expect("create_task response");
        assert!(created.error.is_none());
        let res = created.result.unwrap();
        assert_ne!(res.get("isError"), Some(&json!(true)));
        let text = res["content"][0]["text"].as_str().unwrap().to_string();
        let detail: Value = serde_json::from_str(&text).expect("valid task detail json");
        let task_key = detail["key"].as_str().unwrap().to_string();
        assert!(task_key.starts_with("WRK-"));

        let attached = handle_mcp_request(
            &db,
            None,
            rpc(
                Some(json!(25)),
                "tools/call",
                json!({
                    "name": "add_attachment",
                    "arguments": {
                        "task": task_key,
                        "path": std::env::temp_dir().display().to_string(),
                        "note": "Temp dir context"
                    }
                }),
            ),
        )
        .expect("add_attachment response");
        assert!(attached.error.is_none());
        let att_res = attached.result.unwrap();
        assert_ne!(att_res.get("isError"), Some(&json!(true)));
        let att_json: Value =
            serde_json::from_str(att_res["content"][0]["text"].as_str().unwrap()).unwrap();
        let att_id = att_json["id"].as_str().unwrap().to_string();
        assert_eq!(att_json["kind"], "dir");

        let detached = handle_mcp_request(
            &db,
            None,
            rpc(
                Some(json!(26)),
                "tools/call",
                json!({
                    "name": "remove_attachment",
                    "arguments": {
                        "attachment_id": att_id
                    }
                }),
            ),
        )
        .expect("remove_attachment response");
        assert!(detached.error.is_none());
        assert_ne!(
            detached.result.as_ref().unwrap().get("isError"),
            Some(&json!(true))
        );

        let moved = handle_mcp_request(
            &db,
            None,
            rpc(
                Some(json!(3)),
                "tools/call",
                json!({
                    "name": "move_task",
                    "arguments": {
                        "task": task_key,
                        "status": "done"
                    }
                }),
            ),
        )
        .expect("move_task response");
        assert!(moved.error.is_none());
        assert_ne!(
            moved.result.as_ref().unwrap().get("isError"),
            Some(&json!(true))
        );

        let summary = handle_mcp_request(
            &db,
            None,
            rpc(
                Some(json!(4)),
                "resources/read",
                json!({ "uri": "trk://board/summary" }),
            ),
        )
        .expect("resources/read response");
        assert!(summary.error.is_none());

        cleanup(&path);
    }

    #[test]
    fn apply_sync_event_mcp_tool_is_idempotent() {
        let (db, path) = temp_db();

        let first = handle_mcp_request(
            &db,
            None,
            rpc(
                Some(json!(10)),
                "tools/call",
                json!({
                    "name": "apply_sync_event",
                    "arguments": {
                        "operation_id": "mcp-sync-op-1",
                        "actor": "track-sync",
                        "link": {
                            "kind": "pr",
                            "external_id": "https://github.com/OneZee23/track/pull/2",
                            "label": "PR #2 · v0.0.3 Ambient Sync Core"
                        },
                        "create": {
                            "title": "Ambient Sync Core",
                            "space": "WRK",
                            "status": "in_progress",
                            "priority": 2
                        }
                    }
                }),
            ),
        )
        .expect("apply_sync_event response");
        assert!(first.error.is_none());
        let first_res = first.result.unwrap();
        assert_ne!(first_res.get("isError"), Some(&json!(true)));
        let parsed: Value =
            serde_json::from_str(first_res["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(parsed["applied"], true);
        assert_eq!(parsed["outcome"], "created");
        assert_eq!(parsed["task"]["links"].as_array().unwrap().len(), 1);

        let replay = handle_mcp_request(
            &db,
            None,
            rpc(
                Some(json!(11)),
                "tools/call",
                json!({
                    "name": "apply_sync_event",
                    "arguments": {
                        "operation_id": "mcp-sync-op-1",
                        "actor": "track-sync"
                    }
                }),
            ),
        )
        .expect("replay response");
        let replay_res = replay.result.unwrap();
        assert_ne!(replay_res.get("isError"), Some(&json!(true)));
        let replay_parsed: Value =
            serde_json::from_str(replay_res["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(replay_parsed["applied"], false);
        assert_eq!(replay_parsed["outcome"], "duplicate");

        cleanup(&path);
    }
}
