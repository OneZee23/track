use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Context, Result};
use chrono::{Duration, Utc};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use uuid::Uuid;

use crate::models::{
    Attachment, BoardSummary, BootstrapPayload, Column, ColumnCount, Comment,
    CreateAttachmentInput, CreateColumnInput, CreateCommentInput, CreateSpaceInput,
    CreateSubtaskInput, CreateTaskInput, CreateTaskLinkInput, MoveTaskInput, Space, Subtask,
    SyncEventInput, SyncEventResult, Task, TaskDetail, TaskFilter, TaskLink, UpdateColumnInput,
    UpdateSubtaskInput, UpdateTaskInput,
};

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        if let Some(parent) = path.as_ref().parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "busy_timeout", 5000i64)?;

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        db.seed_defaults()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS spaces (
                id TEXT PRIMARY KEY,
                key TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                color TEXT NOT NULL,
                icon TEXT NOT NULL DEFAULT 'layers',
                next_seq INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS columns (
                id TEXT PRIMARY KEY,
                slug TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                color TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'unstarted',
                position INTEGER NOT NULL,
                is_done INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                key TEXT NOT NULL UNIQUE,
                space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
                status_id TEXT NOT NULL REFERENCES columns(id),
                title TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                priority INTEGER NOT NULL DEFAULT 0,
                labels_json TEXT NOT NULL DEFAULT '[]',
                due_date TEXT,
                estimate TEXT,
                position REAL NOT NULL DEFAULT 1000.0,
                source TEXT NOT NULL DEFAULT 'user',
                archived INTEGER NOT NULL DEFAULT 0,
                revision INTEGER NOT NULL DEFAULT 1,
                manual_status_lock INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                status_changed_at TEXT NOT NULL DEFAULT '',
                last_work_at TEXT NOT NULL DEFAULT '',
                completed_at TEXT
            );

            CREATE INDEX IF NOT EXISTS idx_tasks_status_pos ON tasks(status_id, position);
            CREATE INDEX IF NOT EXISTS idx_tasks_space ON tasks(space_id);
            CREATE INDEX IF NOT EXISTS idx_tasks_archived ON tasks(archived);

            CREATE TABLE IF NOT EXISTS subtasks (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                done INTEGER NOT NULL DEFAULT 0,
                position INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_subtasks_task ON subtasks(task_id, position);

            CREATE TABLE IF NOT EXISTS comments (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
                author TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'comment',
                body TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_comments_task ON comments(task_id, created_at);

            CREATE TABLE IF NOT EXISTS attachments (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
                path TEXT NOT NULL,
                name TEXT NOT NULL,
                kind TEXT NOT NULL DEFAULT 'file',
                note TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_attachments_task ON attachments(task_id, created_at);

            CREATE TABLE IF NOT EXISTS task_links (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
                kind TEXT NOT NULL,
                external_id TEXT NOT NULL,
                label TEXT NOT NULL DEFAULT '',
                segment TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                UNIQUE(task_id, kind, external_id)
            );

            CREATE INDEX IF NOT EXISTS idx_task_links_task ON task_links(task_id);
            CREATE INDEX IF NOT EXISTS idx_task_links_ext ON task_links(kind, external_id);

            CREATE TABLE IF NOT EXISTS sync_operations (
                operation_id TEXT PRIMARY KEY,
                task_id TEXT,
                actor TEXT NOT NULL,
                action TEXT NOT NULL,
                outcome TEXT NOT NULL,
                detail TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            "#,
        )?;

        // Idempotent schema migrations for existing databases
        let existing_cols: Vec<String> = {
            let mut stmt = conn.prepare("PRAGMA table_info(tasks)")?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(1))?
                .filter_map(|r| r.ok())
                .collect();
            rows
        };
        let has_col = |name: &str| existing_cols.iter().any(|n| n == name);

        if !has_col("status_changed_at") {
            conn.execute(
                "ALTER TABLE tasks ADD COLUMN status_changed_at TEXT NOT NULL DEFAULT ''",
                [],
            )?;
        }
        if !has_col("revision") {
            conn.execute(
                "ALTER TABLE tasks ADD COLUMN revision INTEGER NOT NULL DEFAULT 1",
                [],
            )?;
        }
        if !has_col("manual_status_lock") {
            conn.execute(
                "ALTER TABLE tasks ADD COLUMN manual_status_lock INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }
        if !has_col("last_work_at") {
            conn.execute(
                "ALTER TABLE tasks ADD COLUMN last_work_at TEXT NOT NULL DEFAULT ''",
                [],
            )?;
        }

        conn.execute(
            "UPDATE tasks SET status_changed_at = updated_at WHERE status_changed_at = '' OR status_changed_at IS NULL",
            [],
        )?;
        conn.execute(
            "UPDATE tasks SET last_work_at = updated_at WHERE last_work_at = '' OR last_work_at IS NULL",
            [],
        )?;

        Ok(())
    }

    fn seed_defaults(&self) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

        let col_count: i64 = tx.query_row("SELECT COUNT(*) FROM columns", [], |r| r.get(0))?;
        if col_count == 0 {
            let defaults = [
                ("backlog", "Бэклог", "#2AC3B2", "backlog", 0, 0),
                (
                    "ready",
                    "Можно брать в работу",
                    "#3B9EFF",
                    "unstarted",
                    1,
                    0,
                ),
                ("in_progress", "В работе", "#FFD52E", "started", 2, 0),
                ("review", "Ревью", "#FF4D6D", "review", 3, 0),
                ("testing", "Тестируется", "#A78BFA", "testing", 4, 0),
                ("done", "Готово", "#4CD964", "completed", 5, 1),
            ];
            for (slug, name, color, kind, pos, is_done) in defaults {
                tx.execute(
                    "INSERT INTO columns (id, slug, name, color, kind, position, is_done) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![Uuid::new_v4().to_string(), slug, name, color, kind, pos, is_done],
                )?;
            }
        }

        let space_count: i64 = tx.query_row("SELECT COUNT(*) FROM spaces", [], |r| r.get(0))?;
        if space_count == 0 {
            let wrk_id = Uuid::new_v4().to_string();
            let lif_id = Uuid::new_v4().to_string();

            tx.execute(
                "INSERT INTO spaces (id, key, name, color, icon, next_seq, created_at) VALUES (?1, 'WRK', 'Работа', '#3B9EFF', 'cube', 1, ?2)",
                params![wrk_id, now],
            )?;
            tx.execute(
                "INSERT INTO spaces (id, key, name, color, icon, next_seq, created_at) VALUES (?1, 'LIF', 'Жизнь', '#38B26E', 'cube', 1, ?2)",
                params![lif_id, now],
            )?;

            // Minimal, clean open-source onboarding tasks (zero personal data)
            Self::insert_task_in_conn(
                &tx,
                CreateTaskInput {
                    space: Some(wrk_id),
                    status: Some("ready".into()),
                    title: "Подключить AI-агента через встроенный MCP".into(),
                    description: Some("Открой Настройки → AI-агенты (MCP) или запусти `trk setup-mcp` в терминале — там готовые команды для Claude Code, Codex, Antigravity и T3 Code.".into()),
                    priority: Some(2),
                    labels: Some(vec!["mcp".into(), "setup".into()]),
                    due_date: None,
                    estimate: None,
                    subtasks: Some(vec![
                        "Скопировать конфиг для своего агента".into(),
                        "Попросить агента создать первую задачу на доске".into(),
                    ]),
                    attachments: None,
                    source: Some("system".into()),
                },
            )?;

            Self::insert_task_in_conn(
                &tx,
                CreateTaskInput {
                    space: Some(lif_id),
                    status: Some("backlog".into()),
                    title: "Выгрузить первые дела из головы в бэклог".into(),
                    description: Some(
                        "Нажми `C` для быстрого создания карточки или `⌘K` для поиска и команд."
                            .into(),
                    ),
                    priority: Some(0),
                    labels: Some(vec!["старт".into()]),
                    due_date: None,
                    estimate: None,
                    subtasks: None,
                    attachments: None,
                    source: Some("system".into()),
                },
            )?;
        }

        tx.commit()?;
        Ok(())
    }

    pub fn bootstrap(
        &self,
        auth_enabled: bool,
        local_desktop: bool,
        include_archived: bool,
    ) -> Result<BootstrapPayload> {
        let spaces = self.list_spaces()?;
        let columns = self.list_columns()?;
        let tasks = self.list_tasks(&TaskFilter {
            include_archived: Some(include_archived),
            ..Default::default()
        })?;
        let labels = self.list_all_labels()?;
        Ok(BootstrapPayload {
            spaces,
            columns,
            tasks,
            labels,
            auth_enabled,
            local_desktop,
        })
    }

    pub fn list_spaces(&self) -> Result<Vec<Space>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, key, name, color, icon, next_seq, created_at FROM spaces ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Space {
                id: row.get(0)?,
                key: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                icon: row.get(4)?,
                next_seq: row.get(5)?,
                created_at: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn create_space(&self, input: CreateSpaceInput) -> Result<Space> {
        let key = input
            .key
            .trim()
            .to_uppercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(6)
            .collect::<String>();
        if key.is_empty() {
            return Err(anyhow!(
                "Ключ пространства должен содержать латинские буквы или цифры"
            ));
        }
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(anyhow!("Название пространства не может быть пустым"));
        }
        let id = Uuid::new_v4().to_string();
        let color = input.color.unwrap_or_else(|| "#5E6AD2".into());
        let icon = input.icon.unwrap_or_else(|| "layers".into());
        let now = Utc::now().to_rfc3339();

        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO spaces (id, key, name, color, icon, next_seq, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
            params![id, key, name, color, icon, now],
        )
        .context("Не удалось создать пространство (возможно, ключ уже занят)")?;

        Ok(Space {
            id,
            key,
            name,
            color,
            icon,
            next_seq: 1,
            created_at: now,
        })
    }

    pub fn delete_space(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM spaces", [], |r| r.get(0))?;
        if count <= 1 {
            return Err(anyhow!("Нельзя удалить последнее пространство"));
        }
        conn.execute("DELETE FROM spaces WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_columns(&self) -> Result<Vec<Column>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, slug, name, color, kind, position, is_done FROM columns ORDER BY position ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Column {
                id: row.get(0)?,
                slug: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                kind: row.get(4)?,
                position: row.get(5)?,
                is_done: row.get::<_, i64>(6)? != 0,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn create_column(&self, input: CreateColumnInput) -> Result<Column> {
        let slug = input
            .slug
            .trim()
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect::<String>();
        if slug.is_empty() {
            return Err(anyhow!("Slug колонки не может быть пустым"));
        }
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(anyhow!("Название колонки не может быть пустым"));
        }

        let conn = self.conn.lock().unwrap();
        let max_pos: i64 =
            conn.query_row("SELECT COALESCE(MAX(position), -1) FROM columns", [], |r| {
                r.get(0)
            })?;
        let id = Uuid::new_v4().to_string();
        let color = input.color.unwrap_or_else(|| "#8B5CF6".into());
        let kind = input.kind.unwrap_or_else(|| "started".into());
        let is_done = input.is_done.unwrap_or(false);
        let position = max_pos + 1;

        conn.execute(
            "INSERT INTO columns (id, slug, name, color, kind, position, is_done) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, slug, name, color, kind, position, if is_done { 1 } else { 0 }],
        )?;

        Ok(Column {
            id,
            slug,
            name,
            color,
            kind,
            position,
            is_done,
        })
    }

    pub fn update_column(&self, id: &str, input: UpdateColumnInput) -> Result<Column> {
        let conn = self.conn.lock().unwrap();
        let mut col: Column = conn
            .query_row(
                "SELECT id, slug, name, color, kind, position, is_done FROM columns WHERE id = ?1 OR slug = ?1",
                params![id],
                |row| {
                    Ok(Column {
                        id: row.get(0)?,
                        slug: row.get(1)?,
                        name: row.get(2)?,
                        color: row.get(3)?,
                        kind: row.get(4)?,
                        position: row.get(5)?,
                        is_done: row.get::<_, i64>(6)? != 0,
                    })
                },
            )
            .context("Колонка не найдена")?;

        if let Some(name) = input.name {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                col.name = trimmed.to_string();
            }
        }
        if let Some(color) = input.color {
            col.color = color;
        }
        if let Some(pos) = input.position {
            col.position = pos;
        }
        if let Some(is_done) = input.is_done {
            col.is_done = is_done;
        }

        conn.execute(
            "UPDATE columns SET name = ?1, color = ?2, position = ?3, is_done = ?4 WHERE id = ?5",
            params![
                col.name,
                col.color,
                col.position,
                if col.is_done { 1 } else { 0 },
                col.id
            ],
        )?;
        Ok(col)
    }

    pub fn delete_column(&self, id: &str) -> Result<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let count: i64 = tx.query_row("SELECT COUNT(*) FROM columns", [], |r| r.get(0))?;
        if count <= 1 {
            return Err(anyhow!("Нельзя удалить последнюю колонку"));
        }
        let fallback_id: String = tx.query_row(
            "SELECT id FROM columns WHERE id != ?1 ORDER BY position ASC LIMIT 1",
            params![id],
            |r| r.get(0),
        )?;
        tx.execute(
            "UPDATE tasks SET status_id = ?1 WHERE status_id = ?2",
            params![fallback_id, id],
        )?;
        let deleted = tx.execute("DELETE FROM columns WHERE id = ?1", params![id])?;
        if deleted == 0 {
            return Err(anyhow!("Колонка не найдена"));
        }
        tx.commit()?;
        Ok(())
    }

    fn resolve_space_id(conn: &Connection, space: Option<&str>) -> Result<(String, String)> {
        if let Some(s) = space {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                let res: Option<(String, String)> = conn
                    .query_row(
                        "SELECT id, key FROM spaces WHERE id = ?1 OR UPPER(key) = UPPER(?1) OR LOWER(name) = LOWER(?1) LIMIT 1",
                        params![trimmed],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?;
                if let Some(found) = res {
                    return Ok(found);
                }
                return Err(anyhow!("Пространство '{}' не найдено", trimmed));
            }
        }
        conn.query_row(
            "SELECT id, key FROM spaces ORDER BY created_at ASC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .context("Нет ни одного пространства")
    }

    fn resolve_column(conn: &Connection, status: Option<&str>) -> Result<Column> {
        if let Some(st) = status {
            let trimmed = st.trim();
            if !trimmed.is_empty() {
                let res: Option<Column> = conn
                    .query_row(
                        "SELECT id, slug, name, color, kind, position, is_done FROM columns WHERE id = ?1 OR LOWER(slug) = LOWER(?1) OR LOWER(name) = LOWER(?1) LIMIT 1",
                        params![trimmed],
                        |row| {
                            Ok(Column {
                                id: row.get(0)?,
                                slug: row.get(1)?,
                                name: row.get(2)?,
                                color: row.get(3)?,
                                kind: row.get(4)?,
                                position: row.get(5)?,
                                is_done: row.get::<_, i64>(6)? != 0,
                            })
                        },
                    )
                    .optional()?;
                if let Some(found) = res {
                    return Ok(found);
                }
                return Err(anyhow!("Статус '{}' не найден", trimmed));
            }
        }
        conn.query_row(
            "SELECT id, slug, name, color, kind, position, is_done FROM columns ORDER BY position ASC LIMIT 1",
            [],
            |row| {
                Ok(Column {
                    id: row.get(0)?,
                    slug: row.get(1)?,
                    name: row.get(2)?,
                    color: row.get(3)?,
                    kind: row.get(4)?,
                    position: row.get(5)?,
                    is_done: row.get::<_, i64>(6)? != 0,
                })
            },
        )
        .context("Нет ни одной колонки")
    }

    fn row_to_task(row: &rusqlite::Row<'_>) -> rusqlite::Result<Task> {
        let labels_raw: String = row.get(10)?;
        let labels: Vec<String> = serde_json::from_str(&labels_raw).unwrap_or_default();
        Ok(Task {
            id: row.get(0)?,
            key: row.get(1)?,
            space_id: row.get(2)?,
            space_key: row.get(3)?,
            space_name: row.get(4)?,
            space_color: row.get(5)?,
            status_id: row.get(6)?,
            status_slug: row.get(7)?,
            title: row.get(8)?,
            description: row.get(9)?,
            priority: row.get(11)?,
            labels,
            due_date: row.get(12)?,
            estimate: row.get(13)?,
            position: row.get(14)?,
            source: row.get(15)?,
            archived: row.get::<_, i64>(16)? != 0,
            revision: row.get(17)?,
            manual_status_lock: row.get::<_, i64>(18)? != 0,
            subtask_total: row.get(19)?,
            subtask_done: row.get(20)?,
            comment_count: row.get(21)?,
            attachment_count: row.get(22)?,
            created_at: row.get(23)?,
            updated_at: row.get(24)?,
            status_changed_at: row.get(25)?,
            last_work_at: row.get(26)?,
            completed_at: row.get(27)?,
        })
    }

    const TASK_SELECT: &'static str = r#"
        SELECT
            t.id, t.key, t.space_id, s.key, s.name, s.color,
            t.status_id, c.slug, t.title, t.description, t.labels_json,
            t.priority, t.due_date, t.estimate, t.position, t.source, t.archived,
            t.revision, t.manual_status_lock,
            (SELECT COUNT(*) FROM subtasks st WHERE st.task_id = t.id) AS subtask_total,
            (SELECT COUNT(*) FROM subtasks st WHERE st.task_id = t.id AND st.done = 1) AS subtask_done,
            (SELECT COUNT(*) FROM comments cm WHERE cm.task_id = t.id AND cm.kind = 'comment') AS comment_count,
            (SELECT COUNT(*) FROM attachments att WHERE att.task_id = t.id) AS attachment_count,
            t.created_at, t.updated_at, t.status_changed_at, t.last_work_at, t.completed_at
        FROM tasks t
        JOIN spaces s ON s.id = t.space_id
        JOIN columns c ON c.id = t.status_id
    "#;

    pub fn list_tasks(&self, filter: &TaskFilter) -> Result<Vec<Task>> {
        let conn = self.conn.lock().unwrap();
        let mut sql = format!("{} WHERE 1=1", Self::TASK_SELECT);
        let mut values: Vec<rusqlite::types::Value> = Vec::new();

        if !filter.include_archived.unwrap_or(false) {
            sql.push_str(" AND t.archived = 0");
        }
        if let Some(ref sp) = filter.space {
            let trimmed = sp.trim();
            if !trimmed.is_empty() && trimmed != "all" {
                sql.push_str(
                    " AND (t.space_id = ? OR UPPER(s.key) = UPPER(?) OR LOWER(s.name) = LOWER(?))",
                );
                values.push(trimmed.to_string().into());
                values.push(trimmed.to_string().into());
                values.push(trimmed.to_string().into());
            }
        }
        if let Some(ref st) = filter.status {
            let trimmed = st.trim();
            if !trimmed.is_empty() {
                sql.push_str(" AND (t.status_id = ? OR LOWER(c.slug) = LOWER(?) OR LOWER(c.name) = LOWER(?))");
                values.push(trimmed.to_string().into());
                values.push(trimmed.to_string().into());
                values.push(trimmed.to_string().into());
            }
        }
        if let Some(prio) = filter.priority {
            sql.push_str(" AND t.priority = ?");
            values.push(prio.into());
        }
        if let Some(ref due) = filter.due_before {
            if !due.trim().is_empty() {
                sql.push_str(" AND t.due_date IS NOT NULL AND t.due_date <= ?");
                values.push(due.trim().to_string().into());
            }
        }
        if let Some(ref q) = filter.search {
            let trimmed = q.trim();
            if !trimmed.is_empty() {
                let pattern = format!("%{}%", trimmed.to_lowercase());
                sql.push_str(" AND (LOWER(t.title) LIKE ? OR LOWER(t.description) LIKE ? OR LOWER(t.key) LIKE ? OR LOWER(t.labels_json) LIKE ?)");
                values.push(pattern.clone().into());
                values.push(pattern.clone().into());
                values.push(pattern.clone().into());
                values.push(pattern.into());
            }
        }

        sql.push_str(" ORDER BY c.position ASC, t.position ASC, t.created_at DESC");

        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(values.iter()), Self::row_to_task)?;
        let mut out = Vec::new();
        for r in rows {
            let task = r?;
            if let Some(ref lbl) = filter.label {
                let needle = lbl.trim().to_lowercase();
                if !needle.is_empty() && !task.labels.iter().any(|l| l.to_lowercase() == needle) {
                    continue;
                }
            }
            out.push(task);
        }
        Ok(out)
    }

    pub fn get_task_detail(&self, id_or_key: &str) -> Result<TaskDetail> {
        let conn = self.conn.lock().unwrap();
        let sql = format!(
            "{} WHERE t.id = ?1 OR UPPER(t.key) = UPPER(?1) LIMIT 1",
            Self::TASK_SELECT
        );
        let task = conn
            .query_row(&sql, params![id_or_key.trim()], Self::row_to_task)
            .context("Задача не найдена")?;

        let mut st_stmt = conn.prepare(
            "SELECT id, task_id, title, done, position, created_at FROM subtasks WHERE task_id = ?1 ORDER BY position ASC, created_at ASC",
        )?;
        let subtasks = st_stmt
            .query_map(params![task.id], |row| {
                Ok(Subtask {
                    id: row.get(0)?,
                    task_id: row.get(1)?,
                    title: row.get(2)?,
                    done: row.get::<_, i64>(3)? != 0,
                    position: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let mut cm_stmt = conn.prepare(
            "SELECT id, task_id, author, kind, body, created_at FROM comments WHERE task_id = ?1 ORDER BY created_at ASC",
        )?;
        let comments = cm_stmt
            .query_map(params![task.id], |row| {
                Ok(Comment {
                    id: row.get(0)?,
                    task_id: row.get(1)?,
                    author: row.get(2)?,
                    kind: row.get(3)?,
                    body: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let mut att_stmt = conn.prepare(
            "SELECT id, task_id, path, name, kind, note, created_at FROM attachments WHERE task_id = ?1 ORDER BY created_at ASC",
        )?;
        let attachments = att_stmt
            .query_map(params![task.id], |row| {
                Ok(Self::build_attachment(
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let mut link_stmt = conn.prepare(
            "SELECT id, task_id, kind, external_id, label, segment, created_at FROM task_links WHERE task_id = ?1 ORDER BY created_at ASC",
        )?;
        let links = link_stmt
            .query_map(params![task.id], |row| {
                Ok(TaskLink {
                    id: row.get(0)?,
                    task_id: row.get(1)?,
                    kind: row.get(2)?,
                    external_id: row.get(3)?,
                    label: row.get(4)?,
                    segment: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(TaskDetail {
            task,
            subtasks,
            comments,
            attachments,
            links,
        })
    }

    fn upsert_task_link_in_conn(
        conn: &Connection,
        task_id: &str,
        link: &CreateTaskLinkInput,
        now: &str,
    ) -> Result<()> {
        let kind = link.kind.trim().to_string();
        let external_id = link.external_id.trim().to_string();
        if kind.is_empty() || external_id.is_empty() {
            return Ok(());
        }
        let label = link.label.as_deref().unwrap_or("").trim().to_string();
        let segment = link.segment.as_deref().unwrap_or("").trim().to_string();
        conn.execute(
            r#"
            INSERT INTO task_links (id, task_id, kind, external_id, label, segment, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(task_id, kind, external_id) DO UPDATE SET
                label = CASE WHEN excluded.label != '' THEN excluded.label ELSE task_links.label END,
                segment = CASE WHEN excluded.segment != '' THEN excluded.segment ELSE task_links.segment END
            "#,
            params![
                Uuid::new_v4().to_string(),
                task_id,
                kind,
                external_id,
                label,
                segment,
                now
            ],
        )?;
        Ok(())
    }

    fn insert_task_in_conn(conn: &Connection, input: CreateTaskInput) -> Result<String> {
        let title = input.title.trim().to_string();
        if title.is_empty() {
            return Err(anyhow!("Заголовок задачи не может быть пустым"));
        }
        let now = Utc::now().to_rfc3339();
        let task_id = Uuid::new_v4().to_string();

        let (space_id, space_key) = Self::resolve_space_id(conn, input.space.as_deref())?;
        let col = Self::resolve_column(conn, input.status.as_deref())?;

        let seq: i64 = conn.query_row(
            "SELECT next_seq FROM spaces WHERE id = ?1",
            params![space_id],
            |r| r.get(0),
        )?;
        conn.execute(
            "UPDATE spaces SET next_seq = ?1 WHERE id = ?2",
            params![seq + 1, space_id],
        )?;
        let key = format!("{}-{}", space_key, seq);

        let max_pos: f64 = conn.query_row(
            "SELECT COALESCE(MAX(position), 0.0) FROM tasks WHERE status_id = ?1 AND archived = 0",
            params![col.id],
            |r| r.get(0),
        )?;
        let position = max_pos + 1000.0;

        let labels: Vec<String> = input
            .labels
            .unwrap_or_default()
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let labels_json = serde_json::to_string(&labels)?;
        let priority = input.priority.unwrap_or(0).clamp(0, 4);
        let source = input.source.unwrap_or_else(|| "user".into());
        let completed_at = if col.is_done { Some(now.clone()) } else { None };
        let due_date = input
            .due_date
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let estimate = input
            .estimate
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        conn.execute(
            r#"
            INSERT INTO tasks (
                id, key, space_id, status_id, title, description, priority,
                labels_json, due_date, estimate, position, source, archived,
                revision, manual_status_lock, created_at, updated_at,
                status_changed_at, last_work_at, completed_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 0, 1, 0, ?13, ?13, ?13, ?13, ?14)
            "#,
            params![
                task_id,
                key,
                space_id,
                col.id,
                title,
                input.description.unwrap_or_default(),
                priority,
                labels_json,
                due_date,
                estimate,
                position,
                source,
                now,
                completed_at
            ],
        )?;

        if let Some(subtasks) = input.subtasks {
            for (idx, st_title) in subtasks.into_iter().enumerate() {
                let trimmed = st_title.trim();
                if !trimmed.is_empty() {
                    conn.execute(
                        "INSERT INTO subtasks (id, task_id, title, done, position, created_at) VALUES (?1, ?2, ?3, 0, ?4, ?5)",
                        params![Uuid::new_v4().to_string(), task_id, trimmed, idx as i64, now],
                    )?;
                }
            }
        }

        if let Some(attachments) = input.attachments {
            for att in attachments {
                Self::insert_attachment_in_conn(conn, &task_id, att, &now)?;
            }
        }

        let activity = format!("Задача создана в колонке «{}»", col.name);
        conn.execute(
            "INSERT INTO comments (id, task_id, author, kind, body, created_at) VALUES (?1, ?2, ?3, 'activity', ?4, ?5)",
            params![Uuid::new_v4().to_string(), task_id, source, activity, now],
        )?;

        Ok(task_id)
    }

    pub fn create_task(&self, input: CreateTaskInput) -> Result<TaskDetail> {
        let task_id = {
            let mut conn = self.conn.lock().unwrap();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let id = Self::insert_task_in_conn(&tx, input)?;
            tx.commit()?;
            id
        };

        self.get_task_detail(&task_id)
    }

    fn update_task_in_conn(
        conn: &Connection,
        id_or_key: &str,
        input: UpdateTaskInput,
    ) -> Result<String> {
        let now = Utc::now().to_rfc3339();
        let current = conn
            .query_row(
                "SELECT id, space_id, status_id, title, description, priority, labels_json, due_date, estimate, position, archived, status_changed_at, completed_at, revision, manual_status_lock, last_work_at FROM tasks WHERE id = ?1 OR UPPER(key) = UPPER(?1) LIMIT 1",
                params![id_or_key.trim()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, i64>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, Option<String>>(7)?,
                        row.get::<_, Option<String>>(8)?,
                        row.get::<_, f64>(9)?,
                        row.get::<_, i64>(10)? != 0,
                        row.get::<_, String>(11)?,
                        row.get::<_, Option<String>>(12)?,
                        row.get::<_, i64>(13)?,
                        row.get::<_, i64>(14)? != 0,
                        row.get::<_, String>(15)?,
                    ))
                },
            )
            .context("Задача не найдена")?;

        let task_id = current.0;
        let mut space_id = current.1;
        let old_status_id = current.2.clone();
        let mut status_id = current.2;
        let mut title = current.3;
        let mut description = current.4;
        let mut priority = current.5;
        let mut labels_json = current.6;
        let mut due_date = current.7;
        let mut estimate = current.8;
        let mut position = current.9;
        let mut archived = current.10;
        let mut status_changed_at = current.11;
        let mut completed_at = current.12;
        let current_revision = current.13;
        let mut manual_status_lock = current.14;
        let mut last_work_at = current.15;
        let actor = input.actor.unwrap_or_else(|| "user".into());
        let is_human = actor == "user";

        if let Some(expected) = input.expected_revision {
            if expected != current_revision {
                return Err(anyhow!(
                    "Конфликт версии: ожидалась ревизия {}, текущая {}",
                    expected,
                    current_revision
                ));
            }
        }

        if let Some(ref sp) = input.space {
            let (new_sp_id, _) = Self::resolve_space_id(conn, Some(sp))?;
            space_id = new_sp_id;
        }

        let mut status_changed_msg: Option<String> = None;
        if let Some(ref st) = input.status {
            let new_col = Self::resolve_column(conn, Some(st))?;
            if new_col.id != old_status_id {
                if !is_human && manual_status_lock {
                    return Err(anyhow!(
                        "Статус задачи закреплён вручную (manual_status_lock)"
                    ));
                }
                let old_name: String = conn
                    .query_row(
                        "SELECT name FROM columns WHERE id = ?1",
                        params![old_status_id],
                        |r| r.get(0),
                    )
                    .unwrap_or_else(|_| "?".into());
                status_id = new_col.id.clone();
                status_changed_at = now.clone();
                last_work_at = now.clone();
                if is_human && input.manual_status_lock.is_none() {
                    manual_status_lock = true;
                }
                if input.position.is_none() {
                    let max_pos: f64 = conn.query_row(
                        "SELECT COALESCE(MAX(position), 0.0) FROM tasks WHERE status_id = ?1 AND archived = 0",
                        params![status_id],
                        |r| r.get(0),
                    )?;
                    position = max_pos + 1000.0;
                }
                if new_col.is_done {
                    completed_at = Some(now.clone());
                } else {
                    completed_at = None;
                }
                status_changed_msg = Some(format!("Статус: {} → {}", old_name, new_col.name));
            }
        }

        if let Some(lock_val) = input.manual_status_lock {
            if is_human || !manual_status_lock {
                manual_status_lock = lock_val;
            }
        }

        if let Some(t) = input.title {
            let trimmed = t.trim();
            if !trimmed.is_empty() {
                title = trimmed.to_string();
            }
        }
        if let Some(d) = input.description {
            description = d;
        }
        if let Some(p) = input.priority {
            priority = p.clamp(0, 4);
        }
        if let Some(lbls) = input.labels {
            let cleaned: Vec<String> = lbls
                .into_iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            labels_json = serde_json::to_string(&cleaned)?;
        }
        if let Some(due_opt) = input.due_date {
            due_date = due_opt
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
        if let Some(est_opt) = input.estimate {
            estimate = est_opt
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
        if let Some(pos) = input.position {
            position = pos;
        }
        if let Some(arch) = input.archived {
            archived = arch;
        }

        let next_revision = current_revision + 1;

        conn.execute(
            r#"
            UPDATE tasks SET
                space_id = ?1, status_id = ?2, title = ?3, description = ?4,
                priority = ?5, labels_json = ?6, due_date = ?7, estimate = ?8,
                position = ?9, archived = ?10, revision = ?11, manual_status_lock = ?12,
                updated_at = ?13, status_changed_at = ?14, last_work_at = ?15,
                completed_at = ?16
            WHERE id = ?17
            "#,
            params![
                space_id,
                status_id,
                title,
                description,
                priority,
                labels_json,
                due_date,
                estimate,
                position,
                if archived { 1 } else { 0 },
                next_revision,
                if manual_status_lock { 1 } else { 0 },
                now,
                status_changed_at,
                last_work_at,
                completed_at,
                task_id
            ],
        )?;

        if let Some(msg) = status_changed_msg {
            conn.execute(
                "INSERT INTO comments (id, task_id, author, kind, body, created_at) VALUES (?1, ?2, ?3, 'activity', ?4, ?5)",
                params![Uuid::new_v4().to_string(), task_id, actor, msg, now],
            )?;
        }

        Ok(task_id)
    }

    pub fn update_task(&self, id_or_key: &str, input: UpdateTaskInput) -> Result<TaskDetail> {
        let task_id = {
            let mut conn = self.conn.lock().unwrap();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let id = Self::update_task_in_conn(&tx, id_or_key, input)?;
            tx.commit()?;
            id
        };

        self.get_task_detail(&task_id)
    }

    pub fn move_task(&self, id_or_key: &str, input: MoveTaskInput) -> Result<TaskDetail> {
        let actor = input.actor.clone().unwrap_or_else(|| "user".into());
        let task_id = {
            let mut conn = self.conn.lock().unwrap();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let id = Self::update_task_in_conn(
                &tx,
                id_or_key,
                UpdateTaskInput {
                    status: Some(input.status),
                    position: input.position,
                    expected_revision: input.expected_revision,
                    actor: Some(actor.clone()),
                    ..Default::default()
                },
            )?;
            if let Some(comment) = input.comment {
                let body = comment.trim().to_string();
                if !body.is_empty() {
                    let now = Utc::now().to_rfc3339();
                    tx.execute(
                        "INSERT INTO comments (id, task_id, author, kind, body, created_at) VALUES (?1, ?2, ?3, 'comment', ?4, ?5)",
                        params![Uuid::new_v4().to_string(), id, actor, body, now],
                    )?;
                    tx.execute(
                        "UPDATE tasks SET last_work_at = ?1, updated_at = ?1 WHERE id = ?2",
                        params![now, id],
                    )?;
                }
            }
            tx.commit()?;
            id
        };
        self.get_task_detail(&task_id)
    }

    /// Atomic, idempotent sync mutation for background automation (`Track Sync`).
    /// Enforces `operation_id` deduplication, optimistic `expected_revision`, archived protection,
    /// and human-priority `manual_status_lock` inside a single IMMEDIATE SQLite transaction.
    pub fn apply_sync_event(&self, input: SyncEventInput) -> Result<SyncEventResult> {
        let op_id = input.operation_id.trim().to_string();
        if op_id.is_empty() {
            return Err(anyhow!("operation_id обязателен"));
        }
        let actor = input
            .actor
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("track-sync")
            .to_string();
        let now = Utc::now().to_rfc3339();

        let (applied, outcome, reason, resolved_task_id): (
            bool,
            String,
            Option<String>,
            Option<String>,
        ) = {
            let mut conn = self.conn.lock().unwrap();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

            // 1. Idempotency check
            let existing_op: Option<(Option<String>, String)> = tx
                .query_row(
                    "SELECT task_id, outcome FROM sync_operations WHERE operation_id = ?1",
                    params![op_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let result = if let Some((prev_task_id, prev_outcome)) = existing_op {
                (
                    false,
                    "duplicate".into(),
                    Some(format!("Операция уже обработана ({prev_outcome})")),
                    prev_task_id,
                )
            } else {
                // 2. Resolve existing task by key/UUID or by link
                let mut target_id: Option<String> = None;
                if let Some(ref ref_str) = input.task {
                    let trimmed = ref_str.trim();
                    if !trimmed.is_empty() {
                        target_id = tx
                            .query_row(
                                "SELECT id FROM tasks WHERE id = ?1 OR UPPER(key) = UPPER(?1) LIMIT 1",
                                params![trimmed],
                                |r| r.get(0),
                            )
                            .optional()?;
                    }
                }
                if target_id.is_none() {
                    if let Some(ref link) = input.link {
                        target_id = tx
                            .query_row(
                                "SELECT task_id FROM task_links WHERE kind = ?1 AND external_id = ?2 ORDER BY created_at DESC LIMIT 1",
                                params![link.kind.trim(), link.external_id.trim()],
                                |r| r.get(0),
                            )
                            .optional()?;
                    }
                }

                // 3. Apply or create
                if let Some(tid) = target_id {
                    let (archived, rev, locked, current_status_id): (bool, i64, bool, String) = tx
                    .query_row(
                        "SELECT archived, revision, manual_status_lock, status_id FROM tasks WHERE id = ?1",
                        params![tid],
                        |r| {
                            Ok((
                                r.get::<_, i64>(0)? != 0,
                                r.get::<_, i64>(1)?,
                                r.get::<_, i64>(2)? != 0,
                                r.get::<_, String>(3)?,
                            ))
                        },
                    )?;

                    if archived {
                        tx.execute(
                        "INSERT INTO sync_operations (operation_id, task_id, actor, action, outcome, detail, created_at) VALUES (?1, ?2, ?3, 'sync', 'rejected_archived', 'Task is archived', ?4)",
                        params![op_id, tid, actor, now],
                    )?;
                        (
                            false,
                            "rejected_archived".into(),
                            Some("Задача в архиве".into()),
                            Some(tid),
                        )
                    } else if input.expected_revision.is_some_and(|exp| exp != rev) {
                        let msg = format!(
                            "Конфликт версии: ожидалась {}, текущая {}",
                            input.expected_revision.unwrap_or_default(),
                            rev
                        );
                        tx.execute(
                        "INSERT INTO sync_operations (operation_id, task_id, actor, action, outcome, detail, created_at) VALUES (?1, ?2, ?3, 'sync', 'rejected_revision', ?4, ?5)",
                        params![op_id, tid, actor, msg, now],
                    )?;
                        (false, "rejected_revision".into(), Some(msg), Some(tid))
                    } else {
                        let wants_status_change = if let Some(ref st) = input.status {
                            let new_col = Self::resolve_column(&tx, Some(st))?;
                            new_col.id != current_status_id
                        } else {
                            false
                        };

                        if wants_status_change && locked {
                            let msg = "Статус закреплён вручную (manual_status_lock)".to_string();
                            tx.execute(
                            "INSERT INTO sync_operations (operation_id, task_id, actor, action, outcome, detail, created_at) VALUES (?1, ?2, ?3, 'sync', 'rejected_locked', ?4, ?5)",
                            params![op_id, tid, actor, msg, now],
                        )?;
                            (false, "rejected_locked".into(), Some(msg), Some(tid))
                        } else {
                            if wants_status_change {
                                Self::update_task_in_conn(
                                    &tx,
                                    &tid,
                                    UpdateTaskInput {
                                        status: input.status.clone(),
                                        expected_revision: Some(rev),
                                        actor: Some(actor.clone()),
                                        ..Default::default()
                                    },
                                )?;
                            }
                            if let Some(ref comment) = input.comment {
                                let body = comment.trim().to_string();
                                if !body.is_empty() {
                                    tx.execute(
                                    "INSERT INTO comments (id, task_id, author, kind, body, created_at) VALUES (?1, ?2, ?3, 'comment', ?4, ?5)",
                                    params![Uuid::new_v4().to_string(), tid, actor, body, now],
                                )?;
                                    tx.execute(
                                    "UPDATE tasks SET revision = revision + 1, last_work_at = ?1, updated_at = ?1 WHERE id = ?2",
                                    params![now, tid],
                                )?;
                                }
                            }
                            if let Some(ref link) = input.link {
                                Self::upsert_task_link_in_conn(&tx, &tid, link, &now)?;
                            }
                            tx.execute(
                            "INSERT INTO sync_operations (operation_id, task_id, actor, action, outcome, detail, created_at) VALUES (?1, ?2, ?3, 'sync', 'applied', '', ?4)",
                            params![op_id, tid, actor, now],
                        )?;
                            (true, "applied".into(), None, Some(tid))
                        }
                    }
                } else if let Some(mut create_input) = input.create {
                    if create_input.source.is_none() {
                        create_input.source = Some(actor.clone());
                    }
                    let new_id = Self::insert_task_in_conn(&tx, create_input)?;
                    if let Some(ref link) = input.link {
                        Self::upsert_task_link_in_conn(&tx, &new_id, link, &now)?;
                    }
                    if let Some(ref comment) = input.comment {
                        let body = comment.trim().to_string();
                        if !body.is_empty() {
                            tx.execute(
                            "INSERT INTO comments (id, task_id, author, kind, body, created_at) VALUES (?1, ?2, ?3, 'comment', ?4, ?5)",
                            params![Uuid::new_v4().to_string(), new_id, actor, body, now],
                        )?;
                        }
                    }
                    tx.execute(
                    "INSERT INTO sync_operations (operation_id, task_id, actor, action, outcome, detail, created_at) VALUES (?1, ?2, ?3, 'create', 'created', '', ?4)",
                    params![op_id, new_id, actor, now],
                )?;
                    (true, "created".into(), None, Some(new_id))
                } else {
                    tx.execute(
                    "INSERT INTO sync_operations (operation_id, task_id, actor, action, outcome, detail, created_at) VALUES (?1, NULL, ?2, 'sync', 'not_found', 'Target task not found', ?3)",
                    params![op_id, actor, now],
                )?;
                    (
                        false,
                        "not_found".into(),
                        Some("Целевая задача не найдена".into()),
                        None,
                    )
                }
            };

            tx.commit()?;
            result
        };

        let task = match resolved_task_id {
            Some(ref id) => self.get_task_detail(id).ok(),
            None => None,
        };

        Ok(SyncEventResult {
            applied,
            outcome,
            reason,
            task,
        })
    }

    pub fn delete_task(&self, id_or_key: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let affected = conn.execute(
            "DELETE FROM tasks WHERE id = ?1 OR UPPER(key) = UPPER(?1)",
            params![id_or_key.trim()],
        )?;
        if affected == 0 {
            return Err(anyhow!("Задача не найдена"));
        }
        Ok(())
    }

    pub fn add_subtask(&self, id_or_key: &str, input: CreateSubtaskInput) -> Result<Subtask> {
        let title = input.title.trim().to_string();
        if title.is_empty() {
            return Err(anyhow!("Название подзадачи не может быть пустым"));
        }
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().unwrap();
        let task_id: String = conn
            .query_row(
                "SELECT id FROM tasks WHERE id = ?1 OR UPPER(key) = UPPER(?1) LIMIT 1",
                params![id_or_key.trim()],
                |r| r.get(0),
            )
            .context("Задача не найдена")?;
        let max_pos: i64 = conn.query_row(
            "SELECT COALESCE(MAX(position), -1) FROM subtasks WHERE task_id = ?1",
            params![task_id],
            |r| r.get(0),
        )?;
        let id = Uuid::new_v4().to_string();
        let pos = max_pos + 1;
        conn.execute(
            "INSERT INTO subtasks (id, task_id, title, done, position, created_at) VALUES (?1, ?2, ?3, 0, ?4, ?5)",
            params![id, task_id, title, pos, now],
        )?;
        conn.execute(
            "UPDATE tasks SET updated_at = ?1 WHERE id = ?2",
            params![now, task_id],
        )?;

        Ok(Subtask {
            id,
            task_id,
            title,
            done: false,
            position: pos,
            created_at: now,
        })
    }

    pub fn update_subtask(&self, subtask_id: &str, input: UpdateSubtaskInput) -> Result<Subtask> {
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().unwrap();
        let mut st: Subtask = conn
            .query_row(
                "SELECT id, task_id, title, done, position, created_at FROM subtasks WHERE id = ?1",
                params![subtask_id],
                |row| {
                    Ok(Subtask {
                        id: row.get(0)?,
                        task_id: row.get(1)?,
                        title: row.get(2)?,
                        done: row.get::<_, i64>(3)? != 0,
                        position: row.get(4)?,
                        created_at: row.get(5)?,
                    })
                },
            )
            .context("Подзадача не найдена")?;

        if let Some(t) = input.title {
            let trimmed = t.trim();
            if !trimmed.is_empty() {
                st.title = trimmed.to_string();
            }
        }
        if let Some(d) = input.done {
            st.done = d;
        }
        conn.execute(
            "UPDATE subtasks SET title = ?1, done = ?2 WHERE id = ?3",
            params![st.title, if st.done { 1 } else { 0 }, st.id],
        )?;
        conn.execute(
            "UPDATE tasks SET updated_at = ?1 WHERE id = ?2",
            params![now, st.task_id],
        )?;
        Ok(st)
    }

    pub fn delete_subtask(&self, subtask_id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM subtasks WHERE id = ?1", params![subtask_id])?;
        Ok(())
    }

    pub fn add_comment(&self, id_or_key: &str, input: CreateCommentInput) -> Result<Comment> {
        let body = input.body.trim().to_string();
        if body.is_empty() {
            return Err(anyhow!("Текст комментария не может быть пустым"));
        }
        let author = input.author.unwrap_or_else(|| "user".into());
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().unwrap();
        let task_id: String = conn
            .query_row(
                "SELECT id FROM tasks WHERE id = ?1 OR UPPER(key) = UPPER(?1) LIMIT 1",
                params![id_or_key.trim()],
                |r| r.get(0),
            )
            .context("Задача не найдена")?;
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO comments (id, task_id, author, kind, body, created_at) VALUES (?1, ?2, ?3, 'comment', ?4, ?5)",
            params![id, task_id, author, body, now],
        )?;
        conn.execute(
            "UPDATE tasks SET updated_at = ?1 WHERE id = ?2",
            params![now, task_id],
        )?;

        Ok(Comment {
            id,
            task_id,
            author,
            kind: "comment".into(),
            body,
            created_at: now,
        })
    }

    fn percent_decode_path(input: &str) -> String {
        let bytes = input.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' && i + 2 < bytes.len() {
                if let (Some(hi), Some(lo)) = (
                    (bytes[i + 1] as char).to_digit(16),
                    (bytes[i + 2] as char).to_digit(16),
                ) {
                    out.push(((hi << 4) | lo) as u8);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8(out).unwrap_or_else(|_| input.to_string())
    }

    fn normalize_attachment_path(raw: &str) -> Result<(String, bool)> {
        let mut s = raw.trim().to_string();
        if s.len() >= 2
            && ((s.starts_with('"') && s.ends_with('"'))
                || (s.starts_with('\'') && s.ends_with('\'')))
        {
            s = s[1..s.len() - 1].trim().to_string();
        }
        if let Some(rest) = s
            .strip_prefix("file://localhost")
            .or_else(|| s.strip_prefix("file://"))
        {
            s = Self::percent_decode_path(rest);
        }
        if s.is_empty() || s.contains('\0') {
            return Err(anyhow!("Путь к файлу или папке не может быть пустым"));
        }
        let had_trailing_slash = s.len() > 1 && s.ends_with('/');
        if s == "~" {
            if let Ok(home) = std::env::var("HOME") {
                s = home;
            }
        } else if let Some(rest) = s.strip_prefix("~/") {
            if let Ok(home) = std::env::var("HOME") {
                let home_trimmed = home.trim_end_matches('/');
                s = format!("{}/{}", home_trimmed, rest);
            }
        }
        while s.len() > 1 && s.ends_with('/') {
            s.pop();
        }
        Ok((s, had_trailing_slash))
    }

    fn format_display_path(path: &str) -> String {
        if let Ok(home) = std::env::var("HOME") {
            let home_trimmed = home.trim_end_matches('/');
            if !home_trimmed.is_empty() {
                if path == home_trimmed {
                    return "~".to_string();
                }
                if let Some(rest) = path.strip_prefix(home_trimmed) {
                    if rest.starts_with('/') {
                        return format!("~{}", rest);
                    }
                }
            }
        }
        path.to_string()
    }

    fn build_attachment(
        id: String,
        task_id: String,
        path: String,
        name: String,
        stored_kind: String,
        note: String,
        created_at: String,
    ) -> Attachment {
        let p = Path::new(&path);
        let (exists, kind, size_bytes, item_count) = match std::fs::metadata(p) {
            Ok(meta) => {
                if meta.is_dir() {
                    let count = std::fs::read_dir(p)
                        .ok()
                        .map(|rd| rd.take(1000).filter_map(|e| e.ok()).count());
                    (true, "dir".to_string(), None, count)
                } else {
                    (true, "file".to_string(), Some(meta.len()), None)
                }
            }
            Err(_) => (false, stored_kind, None, None),
        };
        let display_path = Self::format_display_path(&path);
        Attachment {
            id,
            task_id,
            path,
            display_path,
            name,
            kind,
            note,
            exists,
            size_bytes,
            item_count,
            created_at,
        }
    }

    fn insert_attachment_in_conn(
        conn: &Connection,
        task_id: &str,
        input: CreateAttachmentInput,
        now: &str,
    ) -> Result<Attachment> {
        let (path, had_trailing_slash) = Self::normalize_attachment_path(&input.path)?;
        let meta = std::fs::metadata(&path).ok();
        let kind = match &meta {
            Some(m) if m.is_dir() => "dir".to_string(),
            Some(_) => "file".to_string(),
            None if had_trailing_slash => "dir".to_string(),
            None => "file".to_string(),
        };
        let default_name = Path::new(&path)
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&path)
            .to_string();
        let name = input
            .name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or(default_name);
        let note = input.note.map(|s| s.trim().to_string()).unwrap_or_default();

        // Deduplicate by (task_id, path): update metadata if already attached
        let existing: Option<(String, String)> = conn
            .query_row(
                "SELECT id, created_at FROM attachments WHERE task_id = ?1 AND path = ?2 LIMIT 1",
                params![task_id, path],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;

        let (id, created_at) = if let Some((existing_id, existing_created)) = existing {
            conn.execute(
                "UPDATE attachments SET name = ?1, kind = ?2, note = CASE WHEN ?3 != '' THEN ?3 ELSE note END WHERE id = ?4",
                params![name, kind, note, existing_id],
            )?;
            let final_note: String = conn.query_row(
                "SELECT note FROM attachments WHERE id = ?1",
                params![existing_id],
                |r| r.get(0),
            )?;
            conn.execute(
                "UPDATE tasks SET updated_at = ?1 WHERE id = ?2",
                params![now, task_id],
            )?;
            return Ok(Self::build_attachment(
                existing_id,
                task_id.to_string(),
                path,
                name,
                kind,
                final_note,
                existing_created,
            ));
        } else {
            let new_id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO attachments (id, task_id, path, name, kind, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![new_id, task_id, path, name, kind, note, now],
            )?;
            (new_id, now.to_string())
        };

        conn.execute(
            "UPDATE tasks SET updated_at = ?1 WHERE id = ?2",
            params![now, task_id],
        )?;

        Ok(Self::build_attachment(
            id,
            task_id.to_string(),
            path,
            name,
            kind,
            note,
            created_at,
        ))
    }

    pub fn add_attachment(
        &self,
        id_or_key: &str,
        input: CreateAttachmentInput,
    ) -> Result<Attachment> {
        let now = Utc::now().to_rfc3339();
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let task_id: String = tx
            .query_row(
                "SELECT id FROM tasks WHERE id = ?1 OR UPPER(key) = UPPER(?1) LIMIT 1",
                params![id_or_key.trim()],
                |r| r.get(0),
            )
            .context("Задача не найдена")?;
        let att = Self::insert_attachment_in_conn(&tx, &task_id, input, &now)?;
        tx.commit()?;
        Ok(att)
    }

    pub fn get_attachment(&self, attachment_id: &str) -> Result<Attachment> {
        let conn = self.conn.lock().unwrap();
        let att = conn
            .query_row(
                "SELECT id, task_id, path, name, kind, note, created_at FROM attachments WHERE id = ?1 LIMIT 1",
                params![attachment_id.trim()],
                |row| {
                    Ok(Self::build_attachment(
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                    ))
                },
            )
            .context("Вложение не найдено")?;
        Ok(att)
    }

    pub fn delete_attachment(&self, attachment_id: &str) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let task_id: Option<String> = tx
            .query_row(
                "SELECT task_id FROM attachments WHERE id = ?1",
                params![attachment_id.trim()],
                |r| r.get(0),
            )
            .optional()?;
        let affected = tx.execute(
            "DELETE FROM attachments WHERE id = ?1",
            params![attachment_id.trim()],
        )?;
        if affected == 0 {
            return Err(anyhow!("Вложение не найдено"));
        }
        if let Some(tid) = task_id {
            tx.execute(
                "UPDATE tasks SET updated_at = ?1 WHERE id = ?2",
                params![now, tid],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn archive_done_tasks(&self, older_than_days: i64) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        let cutoff = (Utc::now() - Duration::days(older_than_days.max(0))).to_rfc3339();
        let count = conn.execute(
            r#"
            UPDATE tasks
            SET archived = 1, updated_at = ?1
            WHERE archived = 0
              AND status_id IN (SELECT id FROM columns WHERE is_done = 1)
              AND (completed_at IS NULL OR completed_at <= ?2)
            "#,
            params![Utc::now().to_rfc3339(), cutoff],
        )?;
        Ok(count)
    }

    pub fn list_all_labels(&self) -> Result<Vec<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT labels_json FROM tasks WHERE archived = 0")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut set = std::collections::BTreeSet::new();
        for json_str in rows.flatten() {
            if let Ok(vec) = serde_json::from_str::<Vec<String>>(&json_str) {
                for lbl in vec {
                    set.insert(lbl);
                }
            }
        }
        Ok(set.into_iter().collect())
    }

    pub fn get_board_summary(&self, space: Option<String>) -> Result<BoardSummary> {
        let columns = self.list_columns()?;
        let tasks = self.list_tasks(&TaskFilter {
            space,
            include_archived: Some(false),
            ..Default::default()
        })?;
        let today = Utc::now().format("%Y-%m-%d").to_string();

        let by_column = columns
            .iter()
            .map(|c| ColumnCount {
                slug: c.slug.clone(),
                name: c.name.clone(),
                count: tasks.iter().filter(|t| t.status_id == c.id).count() as i64,
            })
            .collect();

        let done_ids: std::collections::HashSet<&str> = columns
            .iter()
            .filter(|c| c.is_done)
            .map(|c| c.id.as_str())
            .collect();

        let overdue = tasks
            .iter()
            .filter(|t| {
                !done_ids.contains(t.status_id.as_str())
                    && t.due_date
                        .as_deref()
                        .map(|d| d <= today.as_str())
                        .unwrap_or(false)
            })
            .cloned()
            .collect();

        let urgent_and_high = tasks
            .iter()
            .filter(|t| {
                !done_ids.contains(t.status_id.as_str()) && (t.priority == 1 || t.priority == 2)
            })
            .cloned()
            .collect();

        let in_progress = tasks
            .iter()
            .filter(|t| t.status_slug == "in_progress")
            .cloned()
            .collect();

        let ready_to_pick = tasks
            .iter()
            .filter(|t| t.status_slug == "ready")
            .cloned()
            .collect();

        Ok(BoardSummary {
            total_active: tasks.len() as i64,
            by_column,
            overdue,
            urgent_and_high,
            in_progress,
            ready_to_pick,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::path::PathBuf;

    struct TempDb {
        path: PathBuf,
    }

    impl TempDb {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("track-test-{}.db", Uuid::new_v4()));
            Self { path }
        }
    }

    impl Drop for TempDb {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
            let _ = std::fs::remove_file(format!("{}-wal", self.path.display()));
            let _ = std::fs::remove_file(format!("{}-shm", self.path.display()));
        }
    }

    #[test]
    fn double_open_is_idempotent_and_persists_data() {
        let tmp = TempDb::new();
        {
            let db = Database::open(&tmp.path).unwrap();
            assert_eq!(db.list_spaces().unwrap().len(), 2);
            assert_eq!(db.list_columns().unwrap().len(), 6);
            assert_eq!(db.list_tasks(&TaskFilter::default()).unwrap().len(), 2);
            db.create_task(CreateTaskInput {
                space: Some("WRK".into()),
                status: Some("backlog".into()),
                title: "Persist check".into(),
                description: Some("Details".into()),
                priority: Some(1),
                labels: Some(vec!["rust".into()]),
                due_date: None,
                estimate: None,
                subtasks: Some(vec!["Step 1".into(), "Step 2".into()]),
                attachments: None,
                source: Some("test".into()),
            })
            .unwrap();
        }

        let reopened = Database::open(&tmp.path).unwrap();
        assert_eq!(reopened.list_spaces().unwrap().len(), 2);
        assert_eq!(reopened.list_columns().unwrap().len(), 6);
        let tasks = reopened.list_tasks(&TaskFilter::default()).unwrap();
        assert_eq!(tasks.len(), 3);
        let created = reopened.get_task_detail("WRK-2").unwrap();
        assert_eq!(created.task.title, "Persist check");
        assert_eq!(created.subtasks.len(), 2);
    }

    #[test]
    fn migrates_legacy_schema_without_status_changed_at() {
        let tmp = TempDb::new();
        {
            let conn = Connection::open(&tmp.path).unwrap();
            conn.execute_batch(
                r#"
                CREATE TABLE spaces (
                    id TEXT PRIMARY KEY, key TEXT NOT NULL UNIQUE, name TEXT NOT NULL,
                    color TEXT NOT NULL, icon TEXT NOT NULL DEFAULT 'layers',
                    next_seq INTEGER NOT NULL DEFAULT 2, created_at TEXT NOT NULL
                );
                CREATE TABLE columns (
                    id TEXT PRIMARY KEY, slug TEXT NOT NULL UNIQUE, name TEXT NOT NULL,
                    color TEXT NOT NULL, kind TEXT NOT NULL DEFAULT 'unstarted',
                    position INTEGER NOT NULL, is_done INTEGER NOT NULL DEFAULT 0
                );
                CREATE TABLE tasks (
                    id TEXT PRIMARY KEY, key TEXT NOT NULL UNIQUE,
                    space_id TEXT NOT NULL, status_id TEXT NOT NULL,
                    title TEXT NOT NULL, description TEXT NOT NULL DEFAULT '',
                    priority INTEGER NOT NULL DEFAULT 0, labels_json TEXT NOT NULL DEFAULT '[]',
                    due_date TEXT, estimate TEXT, position REAL NOT NULL DEFAULT 1000.0,
                    source TEXT NOT NULL DEFAULT 'user', archived INTEGER NOT NULL DEFAULT 0,
                    created_at TEXT NOT NULL, updated_at TEXT NOT NULL, completed_at TEXT
                );
                INSERT INTO spaces VALUES ('sp1', 'WRK', 'Work', '#3B9EFF', 'cube', 2, '2026-01-01T00:00:00Z');
                INSERT INTO columns VALUES ('c1', 'backlog', 'Backlog', '#2AC3B2', 'backlog', 0, 0);
                INSERT INTO tasks VALUES ('t1', 'WRK-1', 'sp1', 'c1', 'Legacy task', '', 0, '[]', NULL, NULL, 1000.0, 'user', 0, '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z', NULL);
                "#,
            )
            .unwrap();
        }

        let db = Database::open(&tmp.path).unwrap();
        let detail = db.get_task_detail("WRK-1").unwrap();
        assert_eq!(detail.task.status_changed_at, "2026-01-02T00:00:00Z");
    }

    #[test]
    fn concurrent_connections_allocate_unique_task_keys() {
        let tmp = TempDb::new();
        let _seed = Database::open(&tmp.path).unwrap();

        let p1 = tmp.path.clone();
        let p2 = tmp.path.clone();

        let h1 = std::thread::spawn(move || {
            let db = Database::open(&p1).unwrap();
            (0..20)
                .map(|i| {
                    db.create_task(CreateTaskInput {
                        space: Some("WRK".into()),
                        status: Some("backlog".into()),
                        title: format!("Worker 1 task {i}"),
                        description: None,
                        priority: None,
                        labels: None,
                        due_date: None,
                        estimate: None,
                        subtasks: None,
                        attachments: None,
                        source: Some("worker1".into()),
                    })
                    .unwrap()
                    .task
                    .key
                })
                .collect::<Vec<_>>()
        });

        let h2 = std::thread::spawn(move || {
            let db = Database::open(&p2).unwrap();
            (0..20)
                .map(|i| {
                    db.create_task(CreateTaskInput {
                        space: Some("WRK".into()),
                        status: Some("backlog".into()),
                        title: format!("Worker 2 task {i}"),
                        description: None,
                        priority: None,
                        labels: None,
                        due_date: None,
                        estimate: None,
                        subtasks: None,
                        attachments: None,
                        source: Some("worker2".into()),
                    })
                    .unwrap()
                    .task
                    .key
                })
                .collect::<Vec<_>>()
        });

        let mut keys = HashSet::new();
        for k in h1.join().unwrap().into_iter().chain(h2.join().unwrap()) {
            assert!(keys.insert(k.clone()), "Duplicate key generated: {k}");
        }
        assert_eq!(keys.len(), 40);
    }

    #[test]
    fn move_archive_and_cascade_delete_behave_atomically() {
        let tmp = TempDb::new();
        let db = Database::open(&tmp.path).unwrap();

        let created = db
            .create_task(CreateTaskInput {
                space: Some("WRK".into()),
                status: Some("backlog".into()),
                title: "Lifecycle test".into(),
                description: None,
                priority: Some(2),
                labels: None,
                due_date: None,
                estimate: None,
                subtasks: Some(vec!["Check CI".into()]),
                attachments: None,
                source: None,
            })
            .unwrap();
        assert!(created.task.completed_at.is_none());

        // Move into done sets completed_at and appends comment atomically
        let done = db
            .move_task(
                &created.task.key,
                MoveTaskInput {
                    status: "done".into(),
                    position: None,
                    expected_revision: None,
                    comment: Some("Shipped!".into()),
                    actor: Some("tester".into()),
                },
            )
            .unwrap();
        assert!(done.task.completed_at.is_some());
        assert!(done.comments.iter().any(|c| c.body == "Shipped!"));

        // Move back out of done clears completed_at
        let reopened = db
            .move_task(
                &created.task.key,
                MoveTaskInput {
                    status: "in_progress".into(),
                    position: None,
                    expected_revision: None,
                    comment: None,
                    actor: None,
                },
            )
            .unwrap();
        assert!(reopened.task.completed_at.is_none());

        // Invalid move target does not partially write comment
        let err = db.move_task(
            &created.task.key,
            MoveTaskInput {
                status: "nonexistent_column".into(),
                position: None,
                expected_revision: None,
                comment: Some("Should rollback".into()),
                actor: None,
            },
        );
        assert!(err.is_err());
        let after_err = db.get_task_detail(&created.task.key).unwrap();
        assert!(!after_err
            .comments
            .iter()
            .any(|c| c.body == "Should rollback"));

        // Move back to done and archive
        db.move_task(
            &created.task.key,
            MoveTaskInput {
                status: "done".into(),
                position: None,
                expected_revision: None,
                comment: None,
                actor: None,
            },
        )
        .unwrap();
        let archived_count = db.archive_done_tasks(0).unwrap();
        assert_eq!(archived_count, 1);

        // Cascade delete removes subtasks & comments too
        db.delete_task(&created.task.key).unwrap();
        assert!(db.get_task_detail(&created.task.key).is_err());
    }

    #[test]
    fn attachments_support_files_folders_and_dedup() {
        let tmp = TempDb::new();
        let db = Database::open(&tmp.path).unwrap();

        let dir = std::env::temp_dir().join(format!("track-att-dir-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("menu plan.md");
        std::fs::write(&file, "# Plan\n- Salad").unwrap();

        let created = db
            .create_task(CreateTaskInput {
                space: Some("LIF".into()),
                status: Some("backlog".into()),
                title: "Task with context".into(),
                description: None,
                priority: None,
                labels: None,
                due_date: None,
                estimate: None,
                subtasks: None,
                attachments: Some(vec![CreateAttachmentInput {
                    path: format!("'{}'", dir.display()),
                    name: None,
                    note: Some("Project folder".into()),
                }]),
                source: None,
            })
            .unwrap();

        assert_eq!(created.task.attachment_count, 1);
        assert_eq!(created.attachments.len(), 1);
        assert_eq!(created.attachments[0].kind, "dir");
        assert!(created.attachments[0].exists);
        assert_eq!(created.attachments[0].item_count, Some(1));

        // Attach file via file:// URL with percent-encoded space
        let file_uri = format!("file://{}", file.display().to_string().replace(' ', "%20"));
        let added_file = db
            .add_attachment(
                &created.task.key,
                CreateAttachmentInput {
                    path: file_uri,
                    name: None,
                    note: None,
                },
            )
            .unwrap();
        assert_eq!(added_file.kind, "file");
        assert_eq!(added_file.name, "menu plan.md");
        assert!(added_file.exists);
        assert!(added_file.size_bytes.unwrap_or(0) > 0);

        // Duplicate attach updates instead of duplicating
        let dup = db
            .add_attachment(
                &created.task.key,
                CreateAttachmentInput {
                    path: file.display().to_string(),
                    name: Some("NY Menu".into()),
                    note: Some("Main doc".into()),
                },
            )
            .unwrap();
        assert_eq!(dup.id, added_file.id);
        assert_eq!(dup.name, "NY Menu");
        assert_eq!(dup.note, "Main doc");

        let detail = db.get_task_detail(&created.task.key).unwrap();
        assert_eq!(detail.task.attachment_count, 2);
        assert_eq!(detail.attachments.len(), 2);

        db.delete_attachment(&added_file.id).unwrap();
        let after_del = db.get_task_detail(&created.task.key).unwrap();
        assert_eq!(after_del.task.attachment_count, 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ambient_sync_enforces_idempotency_revision_lock_and_links() {
        let tmp = TempDb::new();
        let db = Database::open(&tmp.path).unwrap();

        // 1. Create via apply_sync_event with a thread link
        let created = db
            .apply_sync_event(SyncEventInput {
                operation_id: "op-create-1".into(),
                task: None,
                status: None,
                comment: Some("Initial sync capture".into()),
                expected_revision: None,
                actor: Some("track-sync".into()),
                link: Some(CreateTaskLinkInput {
                    kind: "t3_thread".into(),
                    external_id: "thread:project:abc:123".into(),
                    label: Some("Работа | OKgpt".into()),
                    segment: Some("DEV-1337".into()),
                }),
                create: Some(CreateTaskInput {
                    space: Some("WRK".into()),
                    status: Some("in_progress".into()),
                    title: "DEV-1337 sync test".into(),
                    description: Some("Created by Track Sync".into()),
                    priority: Some(2),
                    labels: Some(vec!["ok-repo".into()]),
                    due_date: None,
                    estimate: None,
                    subtasks: None,
                    attachments: None,
                    source: None,
                }),
            })
            .unwrap();
        assert!(created.applied);
        assert_eq!(created.outcome, "created");
        let task_detail = created.task.expect("created task detail");
        assert_eq!(task_detail.task.revision, 1);
        assert!(!task_detail.task.manual_status_lock);
        assert_eq!(task_detail.links.len(), 1);
        assert_eq!(task_detail.links[0].kind, "t3_thread");
        let task_key = task_detail.task.key.clone();

        // 2. Duplicate operation_id is a safe no-op
        let dup = db
            .apply_sync_event(SyncEventInput {
                operation_id: "op-create-1".into(),
                task: None,
                status: None,
                comment: None,
                expected_revision: None,
                actor: Some("track-sync".into()),
                link: None,
                create: Some(CreateTaskInput {
                    space: Some("WRK".into()),
                    status: Some("in_progress".into()),
                    title: "Should never duplicate".into(),
                    description: None,
                    priority: None,
                    labels: None,
                    due_date: None,
                    estimate: None,
                    subtasks: None,
                    attachments: None,
                    source: None,
                }),
            })
            .unwrap();
        assert!(!dup.applied);
        assert_eq!(dup.outcome, "duplicate");
        assert_eq!(dup.task.unwrap().task.key, task_key);

        // 3. Resolve existing task purely by task_link (no task key passed) and move to review
        let moved = db
            .apply_sync_event(SyncEventInput {
                operation_id: "op-move-review".into(),
                task: None,
                status: Some("review".into()),
                comment: Some("PR #2187 opened".into()),
                expected_revision: Some(1),
                actor: Some("track-sync".into()),
                link: Some(CreateTaskLinkInput {
                    kind: "t3_thread".into(),
                    external_id: "thread:project:abc:123".into(),
                    label: Some("Работа | OKgpt".into()),
                    segment: Some("DEV-1337".into()),
                }),
                create: None,
            })
            .unwrap();
        assert!(moved.applied);
        assert_eq!(moved.outcome, "applied");
        let moved_task = moved.task.unwrap();
        assert_eq!(moved_task.task.status_slug, "review");
        assert!(moved_task.task.revision > 1);
        assert!(!moved_task.task.manual_status_lock);

        // 4. Stale expected_revision is rejected
        let stale = db
            .apply_sync_event(SyncEventInput {
                operation_id: "op-stale".into(),
                task: Some(task_key.clone()),
                status: Some("done".into()),
                comment: None,
                expected_revision: Some(1),
                actor: Some("track-sync".into()),
                link: None,
                create: None,
            })
            .unwrap();
        assert!(!stale.applied);
        assert_eq!(stale.outcome, "rejected_revision");
        assert_eq!(stale.task.unwrap().task.status_slug, "review");

        // 5. Human drag/move sets manual_status_lock = true and blocks automated status moves
        let user_moved = db
            .move_task(
                &task_key,
                MoveTaskInput {
                    status: "in_progress".into(),
                    position: None,
                    expected_revision: None,
                    comment: None,
                    actor: Some("user".into()),
                },
            )
            .unwrap();
        assert!(user_moved.task.manual_status_lock);
        let locked_rev = user_moved.task.revision;

        let blocked = db
            .apply_sync_event(SyncEventInput {
                operation_id: "op-blocked-by-lock".into(),
                task: Some(task_key.clone()),
                status: Some("done".into()),
                comment: None,
                expected_revision: Some(locked_rev),
                actor: Some("track-sync".into()),
                link: None,
                create: None,
            })
            .unwrap();
        assert!(!blocked.applied);
        assert_eq!(blocked.outcome, "rejected_locked");
        assert_eq!(blocked.task.unwrap().task.status_slug, "in_progress");

        // 6. Unlocking manual_status_lock allows sync status transitions again
        let unlocked = db
            .update_task(
                &task_key,
                UpdateTaskInput {
                    manual_status_lock: Some(false),
                    actor: Some("user".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(!unlocked.task.manual_status_lock);

        let after_unlock = db
            .apply_sync_event(SyncEventInput {
                operation_id: "op-after-unlock".into(),
                task: Some(task_key.clone()),
                status: Some("done".into()),
                comment: Some("Merged".into()),
                expected_revision: Some(unlocked.task.revision),
                actor: Some("track-sync".into()),
                link: None,
                create: None,
            })
            .unwrap();
        assert!(after_unlock.applied);
        assert_eq!(after_unlock.outcome, "applied");
        assert_eq!(after_unlock.task.unwrap().task.status_slug, "done");
    }
}
