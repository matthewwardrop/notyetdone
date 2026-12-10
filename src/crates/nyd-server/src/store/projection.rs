use chrono::Utc;
use uuid::Uuid;

use crate::db::{self, DbConn};
use crate::{
    extract_primary_foreign_id, resolve_project_hierarchy, EntityType, ProjectDocument,
    ProjectHierarchyNode, ProjectView, ServerError, TaskDeadlineView, TaskDocument, TaskDueView,
    TaskDurationView, TaskView,
};

pub fn persist_and_project_document(
    conn: &mut DbConn,
    workspace_id: Uuid,
    document_id: Uuid,
    entity_type: EntityType,
    bytes: &[u8],
) -> Result<u64, ServerError> {
    let seq = db::increment_workspace_seq(conn, &workspace_id.to_string())?;

    db::upsert_document(conn, &db::DocumentRow {
        id: document_id.to_string(),
        workspace_id: workspace_id.to_string(),
        entity_type: entity_type.as_str().to_string(),
        automerge_bytes: bytes.to_vec(),
        last_workspace_seq: seq,
    })?;

    match entity_type {
        EntityType::Project => reproject_server_projects(conn, workspace_id, seq)?,
        EntityType::Task => {
            let doc = TaskDocument::from_bytes(bytes)?;
            project_server_task(conn, &doc, seq)?;
        }
        _ => {}
    }

    Ok(seq as u64)
}

pub fn reproject_server_projects(
    conn: &mut DbConn,
    workspace_id: Uuid,
    seq: i64,
) -> Result<(), ServerError> {
    let blobs = db::list_documents_by_type(conn, &workspace_id.to_string(), "Project")?;
    let mut states = Vec::with_capacity(blobs.len());
    let mut nodes: Vec<ProjectHierarchyNode> = Vec::new();
    for b in blobs {
        let doc = ProjectDocument::from_bytes(&b)?;
        let st = doc.state()?;
        if !st.is_deleted() {
            nodes.push(st.to_hierarchy_node());
        }
        states.push(st);
    }

    let resolved = resolve_project_hierarchy(&nodes);
    for st in states {
        let (eff_parent, has_conflict) = match resolved.get(&st.id) {
            Some(r) => (r.effective_parent_id, r.has_cycle_conflict),
            None => (None, false),
        };
        let is_deleted = if st.is_deleted() { 1 } else { 0 };
        let foreign_sync_ids_json =
            serde_json::to_string(&st.foreign_sync_ids).unwrap_or_else(|_| "{}".to_string());
        db::upsert_project_index(conn, &db::ProjectIndexRow {
            id: st.id.to_string(),
            workspace_id: st.workspace_id.to_string(),
            raw_parent_id: st.parent_project_id.map(|u| u.to_string()),
            effective_parent_id: eff_parent.map(|u| u.to_string()),
            has_cycle_conflict: if has_conflict { 1 } else { 0 },
            name: st.name,
            description: st.description,
            status: st.status.as_str().to_string(),
            priority: st.priority.map(|p| p as i32),
            sort_key: st.sort_key,
            foreign_sync_ids_json,
            deleted: is_deleted,
            last_workspace_seq: seq,
        })?;

        let pid = st.id.to_string();
        let ws_str = st.workspace_id.to_string();
        if is_deleted != 0 {
            db::delete_entity_foreign_ids(conn, &ws_str, &pid)?;
        } else {
            let now = Utc::now().to_rfc3339();
            let mut foreign_rows = Vec::new();
            for (srv, val) in &st.foreign_sync_ids {
                if let Some(fid) = extract_primary_foreign_id(val) {
                    foreign_rows.push(db::EntityForeignIdRow {
                        workspace_id: ws_str.clone(),
                        entity_type: "project".to_string(),
                        service: srv.clone(),
                        foreign_id: fid,
                        entity_id: pid.clone(),
                        raw_json: serde_json::to_string(val).unwrap_or_default(),
                        updated_at: now.clone(),
                    });
                }
            }
            db::replace_entity_foreign_ids(conn, &ws_str, &pid, &foreign_rows)?;
        }
    }
    Ok(())
}

pub fn project_server_task(
    conn: &mut DbConn,
    doc: &TaskDocument,
    seq: i64,
) -> Result<(), ServerError> {
    let st = doc.state()?;
    let is_deleted = if st.is_deleted() { 1 } else { 0 };
    let tid = st.id.to_string();
    let tags_vec: Vec<String> = st.tags.iter().map(|u| u.to_string()).collect();
    let labels_vec: Vec<String> = st.labels.iter().cloned().collect();
    let assignees_vec: Vec<String> = st.assignees.iter().map(|u| u.to_string()).collect();

    let due_date = st.due_date().map(|s| s.to_string());
    let due_json = st.due.as_ref().map(|d| {
        serde_json::to_string(&TaskDueView {
            date: d.date.clone(),
            datetime: d.datetime.clone(),
            timezone: d.timezone.clone(),
        })
        .unwrap()
    });
    let recurrence_json = st.recurrence.as_ref().map(|r| r.to_json());
    let deadline_json = st.deadline.as_ref().map(|dl| {
        serde_json::to_string(&TaskDeadlineView {
            date: dl.date.clone(),
            lang: dl.lang.clone(),
        })
        .unwrap()
    });
    let duration_json = st.duration.as_ref().map(|dur| {
        serde_json::to_string(&TaskDurationView {
            amount: dur.amount,
            unit: dur.unit.as_str().to_string(),
        })
        .unwrap()
    });

    let foreign_sync_ids_json =
        serde_json::to_string(&st.foreign_sync_ids).unwrap_or_else(|_| "{}".to_string());

    db::upsert_task_index(conn, &db::TaskIndexRow {
        id: st.id.to_string(),
        workspace_id: st.workspace_id.to_string(),
        project_id: st.project_id.map(|u| u.to_string()),
        section_id: st.section_id.map(|u| u.to_string()),
        parent_task_id: st.parent_task_id.map(|u| u.to_string()),
        title: st.title,
        description: st.description,
        status: st.status.as_str().to_string(),
        is_completed: if st.is_completed { 1 } else { 0 },
        priority: st.priority.map(|p| p as i32),
        sort_key: st.sort_key,
        day_order: st.day_order,
        is_collapsed: if st.is_collapsed { 1 } else { 0 },
        creator_id: st.creator_id.map(|u| u.to_string()),
        assignee_id: st.assignee_id.map(|u| u.to_string()),
        assigner_id: st.assigner_id.map(|u| u.to_string()),
        completed_by_id: st.completed_by_id.map(|u| u.to_string()),
        start_date: st.start_date,
        due_date,
        due_json,
        recurrence_json,
        deadline_json,
        duration_json,
        completed_at: st.completed_at,
        url: st.url,
        foreign_sync_ids_json,
        created_at: st.created_at,
        updated_at: st.updated_at,
        deleted: is_deleted,
        last_workspace_seq: seq,
    })?;

    db::replace_task_tags(conn, &tid, &tags_vec)?;
    db::replace_task_labels(conn, &tid, &labels_vec)?;
    db::replace_task_assignees(conn, &tid, &assignees_vec)?;

    let ws_str = st.workspace_id.to_string();
    if is_deleted != 0 {
        db::delete_entity_foreign_ids(conn, &ws_str, &tid)?;
    } else {
        let now = Utc::now().to_rfc3339();
        let mut foreign_rows = Vec::new();
        for (srv, val) in &st.foreign_sync_ids {
            if let Some(fid) = extract_primary_foreign_id(val) {
                foreign_rows.push(db::EntityForeignIdRow {
                    workspace_id: ws_str.clone(),
                    entity_type: "task".to_string(),
                    service: srv.clone(),
                    foreign_id: fid,
                    entity_id: tid.clone(),
                    raw_json: serde_json::to_string(val).unwrap_or_default(),
                    updated_at: now.clone(),
                });
            }
        }
        db::replace_entity_foreign_ids(conn, &ws_str, &tid, &foreign_rows)?;
    }

    Ok(())
}

pub fn task_view_from_row(
    row: db::TaskIndexRow,
    tags: Vec<String>,
    labels: Vec<String>,
    assignees: Vec<String>,
) -> TaskView {
    let due = row.due_json.as_deref().and_then(|s| serde_json::from_str(s).ok());
    let recurrence = row
        .recurrence_json
        .as_deref()
        .and_then(|s| serde_json::from_str(s).ok());
    let deadline = row.deadline_json.as_deref().and_then(|s| serde_json::from_str(s).ok());
    let duration = row.duration_json.as_deref().and_then(|s| serde_json::from_str(s).ok());
    let foreign_sync_ids =
        serde_json::from_str(&row.foreign_sync_ids_json).unwrap_or_default();

    TaskView {
        id: row.id,
        workspace_id: row.workspace_id,
        project_id: row.project_id,
        section_id: row.section_id,
        parent_task_id: row.parent_task_id,
        title: row.title,
        description: row.description,
        status: row.status,
        is_completed: row.is_completed != 0,
        priority: row.priority.map(|p| p as i16).or(Some(4)),
        sort_key: row.sort_key,
        day_order: row.day_order,
        is_collapsed: row.is_collapsed != 0,
        creator_id: row.creator_id,
        assignee_id: row.assignee_id,
        assigner_id: row.assigner_id,
        completed_by_id: row.completed_by_id,
        start_date: row.start_date,
        due_date: row.due_date,
        due,
        recurrence,
        deadline,
        duration,
        completed_at: row.completed_at,
        tags,
        labels,
        assignees,
        foreign_sync_ids,
        url: row.url,
        created_at: row.created_at,
        updated_at: row.updated_at,
        deleted: row.deleted != 0,
    }
}

pub fn load_server_task_views_from_rows(
    conn: &mut DbConn,
    rows: Vec<db::TaskIndexRow>,
) -> Result<Vec<TaskView>, ServerError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let tids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let mut tags_map = db::get_task_tags_batch(conn, &tids)?;
    let mut labels_map = db::get_task_labels_batch(conn, &tids)?;
    let mut assignees_map = db::get_task_assignees_batch(conn, &tids)?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let tags = tags_map.remove(&row.id).unwrap_or_default();
        let labels = labels_map.remove(&row.id).unwrap_or_default();
        let assignees = assignees_map.remove(&row.id).unwrap_or_default();
        out.push(task_view_from_row(row, tags, labels, assignees));
    }
    Ok(out)
}

pub fn load_server_task_view(conn: &mut DbConn, id: Uuid) -> Result<TaskView, ServerError> {
    let tid = id.to_string();
    let tags = db::get_task_tags(conn, &tid)?;
    let labels = db::get_task_labels(conn, &tid)?;
    let assignees = db::get_task_assignees(conn, &tid)?;

    let row = db::get_task_index(conn, &tid)?
        .ok_or_else(|| ServerError::NotFound(tid))?;

    Ok(task_view_from_row(row, tags, labels, assignees))
}

pub fn load_server_project_view(conn: &mut DbConn, id: Uuid) -> Result<ProjectView, ServerError> {
    let pid = id.to_string();
    let row = db::get_project_index(conn, &pid)?
        .ok_or_else(|| ServerError::NotFound(pid))?;
    let foreign_sync_ids =
        serde_json::from_str(&row.foreign_sync_ids_json).unwrap_or_default();
    Ok(ProjectView {
        id: row.id,
        workspace_id: row.workspace_id,
        raw_parent_id: row.raw_parent_id,
        effective_parent_id: row.effective_parent_id,
        has_cycle_conflict: row.has_cycle_conflict != 0,
        name: row.name,
        description: row.description,
        status: row.status,
        priority: row.priority.map(|p| p as i16).or(Some(4)),
        sort_key: row.sort_key,
        tags: Vec::new(),
        foreign_sync_ids,
        deleted: row.deleted != 0,
    })
}
