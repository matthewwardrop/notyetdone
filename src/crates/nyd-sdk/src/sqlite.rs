use nyd_core::{
    extract_primary_foreign_id, resolve_project_hierarchy, DurationUnit, EntityType,
    ProjectDocument, ProjectHierarchyNode, TaskDeadline, TaskDocument, TaskDue, TaskDuration,
};
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::error::SdkError;
use crate::types::{
    ProjectView, SavedFilterView, TaskDeadlineView, TaskDueView, TaskDurationView, TaskView,
};

const CURRENT_SCHEMA_VERSION: i32 = 3;

const MIGRATION_V1_BASE: &str = "
    CREATE TABLE IF NOT EXISTS workspace_sync_state (
        workspace_id TEXT PRIMARY KEY,
        last_seen_workspace_seq INTEGER NOT NULL DEFAULT 0
    );

    CREATE TABLE IF NOT EXISTS local_documents (
        id TEXT PRIMARY KEY,
        workspace_id TEXT NOT NULL,
        entity_type TEXT NOT NULL,
        automerge_bytes BLOB NOT NULL,
        dirty INTEGER NOT NULL DEFAULT 1
    );

    CREATE INDEX IF NOT EXISTS idx_local_docs_ws_dirty
        ON local_documents(workspace_id, dirty);

    CREATE TABLE IF NOT EXISTS project_index (
        id TEXT PRIMARY KEY,
        workspace_id TEXT NOT NULL,
        raw_parent_id TEXT,
        effective_parent_id TEXT,
        has_cycle_conflict INTEGER NOT NULL DEFAULT 0,
        name TEXT NOT NULL,
        description TEXT NOT NULL,
        status TEXT NOT NULL,
        priority INTEGER,
        sort_key TEXT NOT NULL,
        foreign_sync_ids_json TEXT NOT NULL DEFAULT '{}',
        deleted INTEGER NOT NULL DEFAULT 0
    );

    CREATE TABLE IF NOT EXISTS project_tags (
        project_id TEXT NOT NULL,
        tag_id TEXT NOT NULL,
        PRIMARY KEY (project_id, tag_id)
    );

    CREATE TABLE IF NOT EXISTS task_index (
        id TEXT PRIMARY KEY,
        workspace_id TEXT NOT NULL,
        project_id TEXT,
        section_id TEXT,
        parent_task_id TEXT,
        title TEXT NOT NULL,
        description TEXT NOT NULL,
        status TEXT NOT NULL,
        is_completed INTEGER NOT NULL DEFAULT 0,
        priority INTEGER,
        sort_key TEXT NOT NULL,
        day_order INTEGER,
        is_collapsed INTEGER NOT NULL DEFAULT 0,
        creator_id TEXT,
        assignee_id TEXT,
        assigner_id TEXT,
        completed_by_id TEXT,
        start_date TEXT,
        due_date TEXT,
        due_json TEXT,
        recurrence_json TEXT,
        deadline_json TEXT,
        duration_json TEXT,
        completed_at TEXT,
        url TEXT,
        foreign_sync_ids_json TEXT NOT NULL DEFAULT '{}',
        created_at TEXT NOT NULL DEFAULT '',
        updated_at TEXT NOT NULL DEFAULT '',
        deleted INTEGER NOT NULL DEFAULT 0
    );

    CREATE INDEX IF NOT EXISTS idx_task_project_sort
        ON task_index(workspace_id, project_id, sort_key, id);

    CREATE TABLE IF NOT EXISTS task_tags (
        task_id TEXT NOT NULL,
        tag_id TEXT NOT NULL,
        PRIMARY KEY (task_id, tag_id)
    );

    CREATE TABLE IF NOT EXISTS task_labels (
        task_id TEXT NOT NULL,
        label TEXT NOT NULL,
        PRIMARY KEY (task_id, label)
    );

    CREATE TABLE IF NOT EXISTS task_assignees (
        task_id TEXT NOT NULL,
        user_id TEXT NOT NULL,
        PRIMARY KEY (task_id, user_id)
    );

    CREATE VIRTUAL TABLE IF NOT EXISTS task_fts USING fts5(
        task_id UNINDEXED,
        title,
        description
    );

    CREATE TABLE IF NOT EXISTS entity_foreign_ids (
        workspace_id TEXT NOT NULL,
        entity_type TEXT NOT NULL,
        service TEXT NOT NULL,
        foreign_id TEXT NOT NULL,
        entity_id TEXT NOT NULL,
        raw_json TEXT NOT NULL,
        updated_at TEXT NOT NULL,
        PRIMARY KEY (workspace_id, entity_type, service, foreign_id)
    );

    CREATE INDEX IF NOT EXISTS idx_entity_foreign_ids_lookup
        ON entity_foreign_ids(workspace_id, entity_type, service, foreign_id);

    CREATE INDEX IF NOT EXISTS idx_entity_foreign_ids_reverse
        ON entity_foreign_ids(workspace_id, entity_id);

    CREATE TABLE IF NOT EXISTS workspace_filters (
        id TEXT PRIMARY KEY,
        workspace_id TEXT NOT NULL,
        name TEXT NOT NULL,
        query TEXT NOT NULL,
        color TEXT,
        sort_key TEXT NOT NULL DEFAULT '',
        created_at TEXT NOT NULL,
        updated_at TEXT NOT NULL
    );

    CREATE INDEX IF NOT EXISTS idx_workspace_filters_ws
        ON workspace_filters(workspace_id, sort_key, created_at);

    DROP TABLE IF EXISTS todoist_import_map;
";

pub(crate) fn init_sqlite_schema(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;",
    )?;

    let current_version: i32 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if current_version >= CURRENT_SCHEMA_VERSION {
        return Ok(());
    }

    if current_version < 1 {
        conn.execute_batch("BEGIN IMMEDIATE;")?;
        if let Err(e) = conn.execute_batch(MIGRATION_V1_BASE) {
            let _ = conn.execute_batch("ROLLBACK;");
            return Err(e);
        }
        conn.execute_batch("PRAGMA user_version = 1; COMMIT;")?;
    }

    if current_version < 2 {
        conn.execute_batch("BEGIN IMMEDIATE;")?;
        let res = (|| -> Result<(), rusqlite::Error> {
            add_column_if_missing(
                conn,
                "project_index",
                "foreign_sync_ids_json",
                "TEXT NOT NULL DEFAULT '{}'",
            )?;
            for (col, def) in [
                ("day_order", "INTEGER"),
                ("is_collapsed", "INTEGER NOT NULL DEFAULT 0"),
                ("creator_id", "TEXT"),
                ("assignee_id", "TEXT"),
                ("assigner_id", "TEXT"),
                ("completed_by_id", "TEXT"),
                ("start_date", "TEXT"),
                ("due_date", "TEXT"),
                ("due_json", "TEXT"),
                ("recurrence_json", "TEXT"),
                ("deadline_json", "TEXT"),
                ("duration_json", "TEXT"),
                ("completed_at", "TEXT"),
                ("url", "TEXT"),
                ("foreign_sync_ids_json", "TEXT NOT NULL DEFAULT '{}'"),
                ("created_at", "TEXT NOT NULL DEFAULT ''"),
                ("updated_at", "TEXT NOT NULL DEFAULT ''"),
            ] {
                add_column_if_missing(conn, "task_index", col, def)?;
            }
            Ok(())
        })();
        if let Err(e) = res {
            let _ = conn.execute_batch("ROLLBACK;");
            return Err(e);
        }
        conn.execute_batch("PRAGMA user_version = 2; COMMIT;")?;
    }

    if current_version < 3 {
        conn.execute_batch("BEGIN IMMEDIATE;")?;
        let res = (|| -> Result<(), rusqlite::Error> {
            add_column_if_missing(
                conn,
                "workspace_filters",
                "sort_key",
                "TEXT NOT NULL DEFAULT ''",
            )?;
            conn.execute_batch(
                "DROP INDEX IF EXISTS idx_workspace_filters_ws;
                 CREATE INDEX IF NOT EXISTS idx_workspace_filters_ws
                     ON workspace_filters(workspace_id, sort_key, created_at);",
            )?;
            Ok(())
        })();
        if let Err(e) = res {
            let _ = conn.execute_batch("ROLLBACK;");
            return Err(e);
        }
        conn.execute_batch("PRAGMA user_version = 3; COMMIT;")?;
    }

    Ok(())
}

fn add_column_if_missing(
    conn: &Connection,
    table: &str,
    column: &str,
    col_def: &str,
) -> Result<(), rusqlite::Error> {
    let pragma = format!("PRAGMA table_info({table})");
    let mut stmt = conn.prepare(&pragma)?;
    let existing: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    if !existing.iter().any(|c| c == column) {
        let alter = format!("ALTER TABLE {table} ADD COLUMN {column} {col_def}");
        conn.execute(&alter, [])?;
    }
    Ok(())
}

pub(crate) fn save_local_document(
    conn: &Connection,
    id: Uuid,
    workspace_id: Uuid,
    entity_type: EntityType,
    bytes: &[u8],
    dirty: bool,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO local_documents (id, workspace_id, entity_type, automerge_bytes, dirty)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
             automerge_bytes = excluded.automerge_bytes,
             dirty = excluded.dirty",
        params![
            id.to_string(),
            workspace_id.to_string(),
            entity_type.as_str(),
            bytes,
            i32::from(dirty)
        ],
    )?;
    Ok(())
}

pub(crate) fn advance_workspace_seq(
    conn: &Connection,
    workspace_id: Uuid,
    seq: u64,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO workspace_sync_state (workspace_id, last_seen_workspace_seq)
         VALUES (?1, ?2)
         ON CONFLICT(workspace_id) DO UPDATE SET
             last_seen_workspace_seq = MAX(last_seen_workspace_seq, excluded.last_seen_workspace_seq)",
        params![workspace_id.to_string(), seq as i64],
    )?;
    Ok(())
}

pub(crate) fn load_local_document_bytes(conn: &Connection, id: Uuid) -> Result<Vec<u8>, SdkError> {
    conn.query_row(
        "SELECT automerge_bytes FROM local_documents WHERE id = ?1",
        params![id.to_string()],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(|| SdkError::NotFound(id.to_string()))
}

pub(crate) fn reproject_workspace_projects(conn: &Connection, workspace_id: Uuid) -> Result<(), SdkError> {
    let mut stmt = conn.prepare(
        "SELECT automerge_bytes FROM local_documents WHERE workspace_id = ?1 AND entity_type = 'Project'",
    )?;
    let blobs: Vec<Vec<u8>> = stmt
        .query_map(params![workspace_id.to_string()], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    let mut states = Vec::with_capacity(blobs.len());
    let mut active_nodes: Vec<ProjectHierarchyNode> = Vec::new();

    for b in blobs {
        let doc = ProjectDocument::from_bytes(&b)?;
        let st = doc.state()?;
        if !st.is_deleted() {
            active_nodes.push(st.to_hierarchy_node());
        }
        states.push(st);
    }

    let resolved_map = resolve_project_hierarchy(&active_nodes);

    for st in states {
        let (effective_parent_id, has_cycle_conflict) = match resolved_map.get(&st.id) {
            Some(r) => (r.effective_parent_id, r.has_cycle_conflict),
            None => (None, false),
        };
        let is_deleted = st.is_deleted();
        let foreign_sync_ids_json =
            serde_json::to_string(&st.foreign_sync_ids).unwrap_or_else(|_| "{}".to_string());
        conn.execute(
            "INSERT INTO project_index (
                id, workspace_id, raw_parent_id, effective_parent_id, has_cycle_conflict,
                name, description, status, priority, sort_key, foreign_sync_ids_json, deleted
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(id) DO UPDATE SET
                raw_parent_id = excluded.raw_parent_id,
                effective_parent_id = excluded.effective_parent_id,
                has_cycle_conflict = excluded.has_cycle_conflict,
                name = excluded.name,
                description = excluded.description,
                status = excluded.status,
                priority = excluded.priority,
                sort_key = excluded.sort_key,
                foreign_sync_ids_json = excluded.foreign_sync_ids_json,
                deleted = excluded.deleted",
            params![
                st.id.to_string(),
                st.workspace_id.to_string(),
                st.parent_project_id.map(|u| u.to_string()),
                effective_parent_id.map(|u| u.to_string()),
                i32::from(has_cycle_conflict),
                st.name,
                st.description,
                st.status.as_str(),
                st.priority,
                st.sort_key,
                foreign_sync_ids_json,
                i32::from(is_deleted),
            ],
        )?;

        let pid = st.id.to_string();
        let ws_str = st.workspace_id.to_string();
        conn.execute(
            "DELETE FROM entity_foreign_ids WHERE workspace_id = ?1 AND entity_id = ?2",
            params![ws_str, pid],
        )?;
        if !is_deleted {
            let now = chrono::Utc::now().to_rfc3339();
            for (srv, val) in &st.foreign_sync_ids {
                if let Some(fid) = extract_primary_foreign_id(val) {
                    conn.execute(
                        "INSERT INTO entity_foreign_ids (
                            workspace_id, entity_type, service, foreign_id, entity_id, raw_json, updated_at
                         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                         ON CONFLICT(workspace_id, entity_type, service, foreign_id) DO UPDATE SET
                            entity_id = excluded.entity_id,
                            raw_json = excluded.raw_json,
                            updated_at = excluded.updated_at",
                        params![
                            ws_str,
                            "project",
                            srv,
                            fid,
                            pid,
                            serde_json::to_string(val).unwrap_or_default(),
                            now,
                        ],
                    )?;
                }
            }
        }

        conn.execute(
            "DELETE FROM project_tags WHERE project_id = ?1",
            params![st.id.to_string()],
        )?;
        for tag_id in &st.tags {
            conn.execute(
                "INSERT INTO project_tags (project_id, tag_id) VALUES (?1, ?2)",
                params![st.id.to_string(), tag_id.to_string()],
            )?;
        }
    }

    Ok(())
}

pub(crate) fn project_single_task(conn: &Connection, doc: &TaskDocument) -> Result<(), SdkError> {
    let st = doc.state()?;
    let due_date = st.due_date().map(|s| s.to_string());
    let due_json = st
        .due
        .as_ref()
        .map(|d| serde_json::to_string(&due_to_view(d)).unwrap());
    let recurrence_json = st.recurrence.as_ref().map(|r| r.to_json());
    let deadline_json = st
        .deadline
        .as_ref()
        .map(|dl| serde_json::to_string(&deadline_to_view(dl)).unwrap());
    let duration_json = st
        .duration
        .as_ref()
        .map(|dur| serde_json::to_string(&duration_to_view(dur)).unwrap());
    let foreign_sync_ids_json =
        serde_json::to_string(&st.foreign_sync_ids).unwrap_or_else(|_| "{}".to_string());
    let is_deleted = st.is_deleted();

    conn.execute(
        "INSERT INTO task_index (
            id, workspace_id, project_id, section_id, parent_task_id, title, description,
            status, is_completed, priority, sort_key, day_order, is_collapsed,
            creator_id, assignee_id, assigner_id, completed_by_id,
            start_date, due_date, due_json, recurrence_json, deadline_json, duration_json,
            completed_at, url, foreign_sync_ids_json, created_at, updated_at, deleted
         ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7,
            ?8, ?9, ?10, ?11, ?12, ?13,
            ?14, ?15, ?16, ?17,
            ?18, ?19, ?20, ?21, ?22, ?23,
            ?24, ?25, ?26, ?27, ?28, ?29
         )
         ON CONFLICT(id) DO UPDATE SET
            project_id = excluded.project_id,
            section_id = excluded.section_id,
            parent_task_id = excluded.parent_task_id,
            title = excluded.title,
            description = excluded.description,
            status = excluded.status,
            is_completed = excluded.is_completed,
            priority = excluded.priority,
            sort_key = excluded.sort_key,
            day_order = excluded.day_order,
            is_collapsed = excluded.is_collapsed,
            creator_id = excluded.creator_id,
            assignee_id = excluded.assignee_id,
            assigner_id = excluded.assigner_id,
            completed_by_id = excluded.completed_by_id,
            start_date = excluded.start_date,
            due_date = excluded.due_date,
            due_json = excluded.due_json,
            recurrence_json = excluded.recurrence_json,
            deadline_json = excluded.deadline_json,
            duration_json = excluded.duration_json,
            completed_at = excluded.completed_at,
            url = excluded.url,
            foreign_sync_ids_json = excluded.foreign_sync_ids_json,
            created_at = excluded.created_at,
            updated_at = excluded.updated_at,
            deleted = excluded.deleted",
        params![
            st.id.to_string(),
            st.workspace_id.to_string(),
            st.project_id.map(|u| u.to_string()),
            st.section_id.map(|u| u.to_string()),
            st.parent_task_id.map(|u| u.to_string()),
            st.title,
            st.description,
            st.status.as_str(),
            i32::from(st.is_completed),
            st.priority,
            st.sort_key,
            st.day_order,
            i32::from(st.is_collapsed),
            st.creator_id.map(|u| u.to_string()),
            st.assignee_id.map(|u| u.to_string()),
            st.assigner_id.map(|u| u.to_string()),
            st.completed_by_id.map(|u| u.to_string()),
            st.start_date,
            due_date,
            due_json,
            recurrence_json,
            deadline_json,
            duration_json,
            st.completed_at,
            st.url,
            foreign_sync_ids_json,
            st.created_at,
            st.updated_at,
            i32::from(is_deleted),
        ],
    )?;

    conn.execute(
        "DELETE FROM task_tags WHERE task_id = ?1",
        params![st.id.to_string()],
    )?;
    for tag_id in &st.tags {
        conn.execute(
            "INSERT INTO task_tags (task_id, tag_id) VALUES (?1, ?2)",
            params![st.id.to_string(), tag_id.to_string()],
        )?;
    }

    conn.execute(
        "DELETE FROM task_labels WHERE task_id = ?1",
        params![st.id.to_string()],
    )?;
    for label in &st.labels {
        conn.execute(
            "INSERT INTO task_labels (task_id, label) VALUES (?1, ?2)",
            params![st.id.to_string(), label],
        )?;
    }

    conn.execute(
        "DELETE FROM task_assignees WHERE task_id = ?1",
        params![st.id.to_string()],
    )?;
    for user_id in &st.assignees {
        conn.execute(
            "INSERT INTO task_assignees (task_id, user_id) VALUES (?1, ?2)",
            params![st.id.to_string(), user_id.to_string()],
        )?;
    }

    conn.execute(
        "DELETE FROM task_fts WHERE task_id = ?1",
        params![st.id.to_string()],
    )?;
    if !is_deleted {
        conn.execute(
            "INSERT INTO task_fts (task_id, title, description) VALUES (?1, ?2, ?3)",
            params![st.id.to_string(), st.title, st.description],
        )?;
    }

    let tid = st.id.to_string();
    let ws_str = st.workspace_id.to_string();
    conn.execute(
        "DELETE FROM entity_foreign_ids WHERE workspace_id = ?1 AND entity_id = ?2",
        params![ws_str, tid],
    )?;
    if !is_deleted {
        let now = chrono::Utc::now().to_rfc3339();
        for (srv, val) in &st.foreign_sync_ids {
            if let Some(fid) = extract_primary_foreign_id(val) {
                conn.execute(
                    "INSERT INTO entity_foreign_ids (
                        workspace_id, entity_type, service, foreign_id, entity_id, raw_json, updated_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                     ON CONFLICT(workspace_id, entity_type, service, foreign_id) DO UPDATE SET
                        entity_id = excluded.entity_id,
                        raw_json = excluded.raw_json,
                        updated_at = excluded.updated_at",
                    params![
                        ws_str,
                        "task",
                        srv,
                        fid,
                        tid,
                        serde_json::to_string(val).unwrap_or_default(),
                        now,
                    ],
                )?;
            }
        }
    }

    Ok(())
}

pub(crate) fn load_project_view(conn: &Connection, id: Uuid) -> Result<ProjectView, SdkError> {
    let mut stmt = conn.prepare(
        "SELECT tag_id FROM project_tags WHERE project_id = ?1 ORDER BY tag_id ASC",
    )?;
    let tags: Vec<String> = stmt
        .query_map(params![id.to_string()], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    conn.query_row(
        "SELECT id, workspace_id, raw_parent_id, effective_parent_id, has_cycle_conflict,
                name, description, status, priority, sort_key, foreign_sync_ids_json, deleted
         FROM project_index WHERE id = ?1",
        params![id.to_string()],
        |row| {
            let fids_json: String = row.get(10)?;
            let foreign_sync_ids = serde_json::from_str(&fids_json).unwrap_or_default();
            Ok(ProjectView {
                id: row.get(0)?,
                workspace_id: row.get(1)?,
                raw_parent_id: row.get(2)?,
                effective_parent_id: row.get(3)?,
                has_cycle_conflict: row.get::<_, i32>(4)? != 0,
                name: row.get(5)?,
                description: row.get(6)?,
                status: row.get(7)?,
                priority: row.get(8)?,
                sort_key: row.get(9)?,
                tags,
                foreign_sync_ids,
                deleted: row.get::<_, i32>(11)? != 0,
            })
        },
    )
    .optional()?
    .ok_or_else(|| SdkError::NotFound(id.to_string()))
}

pub(crate) fn load_task_view(conn: &Connection, id: Uuid) -> Result<TaskView, SdkError> {
    let mut tag_stmt =
        conn.prepare("SELECT tag_id FROM task_tags WHERE task_id = ?1 ORDER BY tag_id ASC")?;
    let tags: Vec<String> = tag_stmt
        .query_map(params![id.to_string()], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    let mut label_stmt =
        conn.prepare("SELECT label FROM task_labels WHERE task_id = ?1 ORDER BY label ASC")?;
    let labels: Vec<String> = label_stmt
        .query_map(params![id.to_string()], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    let mut assign_stmt = conn
        .prepare("SELECT user_id FROM task_assignees WHERE task_id = ?1 ORDER BY user_id ASC")?;
    let assignees: Vec<String> = assign_stmt
        .query_map(params![id.to_string()], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    conn.query_row(
        "SELECT id, workspace_id, project_id, section_id, parent_task_id, title, description,
                status, is_completed, priority, sort_key, day_order, is_collapsed,
                creator_id, assignee_id, assigner_id, completed_by_id,
                start_date, due_date, due_json, recurrence_json, deadline_json, duration_json,
                completed_at, url, foreign_sync_ids_json, created_at, updated_at, deleted
         FROM task_index WHERE id = ?1",
        params![id.to_string()],
        |row| {
            let due_json: Option<String> = row.get(19)?;
            let recurrence_json: Option<String> = row.get(20)?;
            let deadline_json: Option<String> = row.get(21)?;
            let duration_json: Option<String> = row.get(22)?;
            let fids_json: String = row.get(25)?;
            let foreign_sync_ids = serde_json::from_str(&fids_json).unwrap_or_default();

            Ok(TaskView {
                id: row.get(0)?,
                workspace_id: row.get(1)?,
                project_id: row.get(2)?,
                section_id: row.get(3)?,
                parent_task_id: row.get(4)?,
                title: row.get(5)?,
                description: row.get(6)?,
                status: row.get(7)?,
                is_completed: row.get::<_, i32>(8)? != 0,
                priority: row.get(9)?,
                sort_key: row.get(10)?,
                day_order: row.get(11)?,
                is_collapsed: row.get::<_, i32>(12)? != 0,
                creator_id: row.get(13)?,
                assignee_id: row.get(14)?,
                assigner_id: row.get(15)?,
                completed_by_id: row.get(16)?,
                start_date: row.get(17)?,
                due_date: row.get(18)?,
                due: due_json.and_then(|s| serde_json::from_str(&s).ok()),
                recurrence: recurrence_json,
                deadline: deadline_json.and_then(|s| serde_json::from_str(&s).ok()),
                duration: duration_json.and_then(|s| serde_json::from_str(&s).ok()),
                completed_at: row.get(23)?,
                tags,
                labels,
                assignees,
                foreign_sync_ids,
                url: row.get(24)?,
                created_at: row.get(26)?,
                updated_at: row.get(27)?,
                deleted: row.get::<_, i32>(28)? != 0,
            })
        },
    )
    .optional()?
    .ok_or_else(|| SdkError::NotFound(id.to_string()))
}

pub(crate) fn due_from_view(v: &TaskDueView) -> TaskDue {
    TaskDue {
        date: v.date.clone(),
        datetime: v.datetime.clone(),
        timezone: v.timezone.clone(),
    }
}

pub(crate) fn due_to_view(d: &TaskDue) -> TaskDueView {
    TaskDueView {
        date: d.date.clone(),
        datetime: d.datetime.clone(),
        timezone: d.timezone.clone(),
    }
}

pub(crate) fn deadline_from_view(v: &TaskDeadlineView) -> TaskDeadline {
    TaskDeadline {
        date: v.date.clone(),
        lang: v.lang.clone(),
    }
}

pub(crate) fn deadline_to_view(d: &TaskDeadline) -> TaskDeadlineView {
    TaskDeadlineView {
        date: d.date.clone(),
        lang: d.lang.clone(),
    }
}

pub(crate) fn duration_from_view(v: &TaskDurationView) -> TaskDuration {
    TaskDuration {
        amount: v.amount,
        unit: DurationUnit::parse(&v.unit),
    }
}

pub(crate) fn duration_to_view(d: &TaskDuration) -> TaskDurationView {
    TaskDurationView {
        amount: d.amount,
        unit: d.unit.as_str().to_string(),
    }
}

pub(crate) fn load_task_sort_key(conn: &Connection, id: Uuid) -> Result<String, SdkError> {
    conn.query_row(
        "SELECT sort_key FROM task_index WHERE id = ?1",
        params![id.to_string()],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(|| SdkError::NotFound(id.to_string()))
}

pub(crate) fn load_tasks_by_ids(
    conn: &Connection,
    ids: Vec<Uuid>,
) -> Result<Vec<TaskView>, SdkError> {
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        out.push(load_task_view(conn, id)?);
    }
    Ok(out)
}

pub(crate) fn parse_uuid(s: &str) -> Result<Uuid, SdkError> {
    Uuid::parse_str(s).map_err(|e| SdkError::InvalidUuid(format!("{s}: {e}")))
}

pub(crate) fn parse_opt_uuid(s: Option<&str>) -> Result<Option<Uuid>, SdkError> {
    match s {
        Some(v) if !v.is_empty() => Ok(Some(parse_uuid(v)?)),
        _ => Ok(None),
    }
}

pub(crate) fn find_by_foreign_sync_id(
    conn: &Connection,
    workspace_id: &str,
    entity_type: &str,
    service: &str,
    foreign_id: &str,
) -> Result<Option<String>, SdkError> {
    let eid: Option<String> = conn
        .query_row(
            "SELECT entity_id FROM entity_foreign_ids 
             WHERE workspace_id = ?1 AND entity_type = ?2 AND service = ?3 AND foreign_id = ?4",
            params![workspace_id, entity_type, service, foreign_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(eid)
}

pub(crate) fn load_workspace_projects(
    conn: &Connection,
    workspace_id: Uuid,
) -> Result<Vec<ProjectView>, SdkError> {
    let mut stmt = conn.prepare(
        "SELECT id FROM project_index
         WHERE workspace_id = ?1 AND deleted = 0
         ORDER BY sort_key ASC, id ASC",
    )?;
    let ids: Vec<Uuid> = stmt
        .query_map(params![workspace_id.to_string()], |row| {
            let s: String = row.get(0)?;
            Ok(Uuid::parse_str(&s).unwrap())
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        out.push(load_project_view(conn, id)?);
    }
    Ok(out)
}

pub(crate) fn list_saved_filters(
    conn: &Connection,
    workspace_id: Uuid,
) -> Result<Vec<SavedFilterView>, SdkError> {
    let mut stmt = conn.prepare(
        "SELECT id, workspace_id, name, query, color, sort_key, created_at, updated_at
         FROM workspace_filters
         WHERE workspace_id = ?1
         ORDER BY sort_key ASC, created_at ASC, name ASC",
    )?;
    let rows = stmt
        .query_map(params![workspace_id.to_string()], |row| {
            Ok(SavedFilterView {
                id: row.get(0)?,
                workspace_id: row.get(1)?,
                name: row.get(2)?,
                query: row.get(3)?,
                color: row.get(4)?,
                sort_key: row.get(5)?,
                task_count: 0,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub(crate) fn get_last_saved_filter_sort_key(
    conn: &Connection,
    workspace_id: &str,
) -> Result<Option<String>, SdkError> {
    let key = conn
        .query_row(
            "SELECT sort_key FROM workspace_filters
             WHERE workspace_id = ?1 AND sort_key != ''
             ORDER BY sort_key DESC LIMIT 1",
            params![workspace_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(key)
}

pub(crate) fn insert_saved_filter(
    conn: &Connection,
    filter: &SavedFilterView,
) -> Result<(), SdkError> {
    conn.execute(
        "INSERT INTO workspace_filters (id, workspace_id, name, query, color, sort_key, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            filter.id,
            filter.workspace_id,
            filter.name,
            filter.query,
            filter.color,
            filter.sort_key,
            filter.created_at,
            filter.updated_at,
        ],
    )?;
    Ok(())
}

pub(crate) fn update_saved_filter_row(
    conn: &Connection,
    workspace_id: &str,
    filter_id: &str,
    name: Option<&str>,
    query: Option<&str>,
    color: Option<Option<&str>>,
    sort_key: Option<&str>,
    updated_at: &str,
) -> Result<SavedFilterView, SdkError> {
    let mut existing: SavedFilterView = conn
        .query_row(
            "SELECT id, workspace_id, name, query, color, sort_key, created_at, updated_at
             FROM workspace_filters
             WHERE id = ?1 AND workspace_id = ?2",
            params![filter_id, workspace_id],
            |row| {
                Ok(SavedFilterView {
                    id: row.get(0)?,
                    workspace_id: row.get(1)?,
                    name: row.get(2)?,
                    query: row.get(3)?,
                    color: row.get(4)?,
                    sort_key: row.get(5)?,
                    task_count: 0,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            },
        )
        .optional()?
        .ok_or_else(|| SdkError::NotFound(filter_id.to_string()))?;

    if let Some(n) = name {
        existing.name = n.to_string();
    }
    if let Some(q) = query {
        existing.query = q.to_string();
    }
    if let Some(c) = color {
        existing.color = c.map(str::to_string);
    }
    if let Some(sk) = sort_key {
        existing.sort_key = sk.to_string();
    }
    existing.updated_at = updated_at.to_string();

    conn.execute(
        "UPDATE workspace_filters
         SET name = ?1, query = ?2, color = ?3, sort_key = ?4, updated_at = ?5
         WHERE id = ?6 AND workspace_id = ?7",
        params![
            existing.name,
            existing.query,
            existing.color,
            existing.sort_key,
            existing.updated_at,
            existing.id,
            existing.workspace_id,
        ],
    )?;
    Ok(existing)
}

pub(crate) fn delete_saved_filter_row(
    conn: &Connection,
    workspace_id: &str,
    filter_id: &str,
) -> Result<bool, SdkError> {
    let changed = conn.execute(
        "DELETE FROM workspace_filters WHERE id = ?1 AND workspace_id = ?2",
        params![filter_id, workspace_id],
    )?;
    Ok(changed > 0)
}
