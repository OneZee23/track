use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Space {
    pub id: String,
    pub key: String,
    pub name: String,
    pub color: String,
    pub icon: String,
    pub next_seq: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub color: String,
    pub kind: String, // backlog | unstarted | started | review | testing | completed
    pub position: i64,
    pub is_done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subtask {
    pub id: String,
    pub task_id: String,
    pub title: String,
    pub done: bool,
    pub position: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub task_id: String,
    pub author: String,
    pub kind: String, // comment | activity
    pub body: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub task_id: String,
    pub path: String,
    pub display_path: String,
    pub name: String,
    pub kind: String, // file | dir
    pub note: String,
    pub exists: bool,
    pub size_bytes: Option<u64>,
    pub item_count: Option<usize>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskLink {
    pub id: String,
    pub task_id: String,
    pub kind: String, // t3_thread | pr | issue | incident | url
    pub external_id: String,
    pub label: String,
    pub segment: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub key: String,
    pub space_id: String,
    pub space_key: String,
    pub space_name: String,
    pub space_color: String,
    pub status_id: String,
    pub status_slug: String,
    pub title: String,
    pub description: String,
    pub priority: i64, // 0=none, 1=urgent, 2=high, 3=medium, 4=low
    pub labels: Vec<String>,
    pub due_date: Option<String>,
    pub estimate: Option<String>,
    pub position: f64,
    pub source: String, // user | mcp | <agent>
    pub archived: bool,
    pub revision: i64,
    pub manual_status_lock: bool,
    pub subtask_total: i64,
    pub subtask_done: i64,
    pub comment_count: i64,
    pub attachment_count: i64,
    pub created_at: String,
    pub updated_at: String,
    pub status_changed_at: String,
    pub last_work_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDetail {
    #[serde(flatten)]
    pub task: Task,
    pub subtasks: Vec<Subtask>,
    pub comments: Vec<Comment>,
    pub attachments: Vec<Attachment>,
    pub links: Vec<TaskLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootstrapPayload {
    pub spaces: Vec<Space>,
    pub columns: Vec<Column>,
    pub tasks: Vec<Task>,
    pub labels: Vec<String>,
    pub auth_enabled: bool,
    pub local_desktop: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TaskFilter {
    pub space: Option<String>,  // id or key (WRK, LIF)
    pub status: Option<String>, // id or slug
    pub priority: Option<i64>,
    pub label: Option<String>,
    pub search: Option<String>,
    pub include_archived: Option<bool>,
    pub due_before: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateSpaceInput {
    pub key: String,
    pub name: String,
    pub color: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateColumnInput {
    pub slug: String,
    pub name: String,
    pub color: Option<String>,
    pub kind: Option<String>,
    pub is_done: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateColumnInput {
    pub name: Option<String>,
    pub color: Option<String>,
    pub position: Option<i64>,
    pub is_done: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateAttachmentInput {
    pub path: String,
    pub name: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateTaskInput {
    pub space: Option<String>, // space id or key; defaults to WRK / first space
    pub status: Option<String>, // status id or slug; defaults to backlog
    pub title: String,
    pub description: Option<String>,
    pub priority: Option<i64>,
    pub labels: Option<Vec<String>>,
    pub due_date: Option<String>,
    pub estimate: Option<String>,
    pub subtasks: Option<Vec<String>>,
    #[serde(default)]
    pub attachments: Option<Vec<CreateAttachmentInput>>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateTaskInput {
    pub title: Option<String>,
    pub description: Option<String>,
    pub space: Option<String>,
    pub status: Option<String>,
    pub priority: Option<i64>,
    pub labels: Option<Vec<String>>,
    pub due_date: Option<Option<String>>,
    pub estimate: Option<Option<String>>,
    pub position: Option<f64>,
    pub archived: Option<bool>,
    pub manual_status_lock: Option<bool>,
    pub expected_revision: Option<i64>,
    pub actor: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct MoveTaskInput {
    pub status: String, // id or slug
    pub position: Option<f64>,
    pub comment: Option<String>,
    pub expected_revision: Option<i64>,
    pub actor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateTaskLinkInput {
    pub kind: String, // t3_thread | pr | issue | incident | url
    pub external_id: String,
    pub label: Option<String>,
    pub segment: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SyncEventInput {
    pub operation_id: String,
    pub task: Option<String>, // task key or UUID
    pub expected_revision: Option<i64>,
    pub status: Option<String>,
    pub comment: Option<String>,
    pub link: Option<CreateTaskLinkInput>,
    pub create: Option<CreateTaskInput>,
    pub actor: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncEventResult {
    pub applied: bool,
    pub outcome: String, // created | applied | duplicate | rejected_revision | rejected_locked | rejected_archived | not_found
    pub reason: Option<String>,
    pub task: Option<TaskDetail>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateSubtaskInput {
    pub title: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSubtaskInput {
    pub title: Option<String>,
    pub done: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateCommentInput {
    pub body: String,
    pub author: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArchiveDoneInput {
    pub older_than_days: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ColumnCount {
    pub slug: String,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BoardSummary {
    pub total_active: i64,
    pub by_column: Vec<ColumnCount>,
    pub overdue: Vec<Task>,
    pub urgent_and_high: Vec<Task>,
    pub in_progress: Vec<Task>,
    pub ready_to_pick: Vec<Task>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BoardEvent {
    pub kind: String,
    pub entity_id: Option<String>,
    pub timestamp: String,
}
