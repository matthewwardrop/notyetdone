use std::sync::Mutex;

use automerge::AutoCommit;
use chrono::Utc;
use nyd_core::{
    evaluate_filter, fractional_index_between, parse_filter, EntityType, FieldKey, FilterContext,
    FilterExpr, ProjectDocument, ProjectStatus, TaskDocument, TaskStatus,
};
use nyd_core::{DirtyDocRef, PeerSyncSession, SyncWireMessage};
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::error::SdkError;
use crate::sqlite::{
    self, advance_workspace_seq, deadline_from_view, delete_saved_filter_row, due_from_view,
    duration_from_view, get_last_saved_filter_sort_key, init_sqlite_schema, insert_saved_filter,
    list_saved_filters,
    load_tasks_by_ids, load_local_document_bytes, load_project_view, load_task_sort_key,
    load_task_view, load_workspace_projects, parse_opt_uuid, parse_uuid, project_single_task,
    reproject_workspace_projects, save_local_document, update_saved_filter_row,
};
use crate::types::{
    CreateProjectInput, CreateTaskInput, ImportMappingEntry, ProjectView, SavedFilterView,
    TaskFilter, TaskView, UpdateProjectInput, UpdateTaskInput,
};

struct ClientInner {
    conn: Connection,
    actor_user_id: Uuid,
    sync_session: PeerSyncSession,
    batch_depth: usize,
}

#[derive(uniffi::Object)]
pub struct NydClient {
    inner: Mutex<ClientInner>,
}

#[uniffi::export]
impl NydClient {
    #[uniffi::constructor]
    pub fn open(db_path: String, actor_user_id: String) -> Result<Self, SdkError> {
        let user_id = parse_uuid(&actor_user_id)?;
        let conn = Connection::open(db_path)?;
        init_sqlite_schema(&conn)?;
        Ok(Self {
            inner: Mutex::new(ClientInner {
                conn,
                actor_user_id: user_id,
                sync_session: PeerSyncSession::new(),
                batch_depth: 0,
            }),
        })
    }

    #[uniffi::constructor]
    pub fn open_in_memory(actor_user_id: String) -> Result<Self, SdkError> {
        let user_id = parse_uuid(&actor_user_id)?;
        let conn = Connection::open_in_memory()?;
        init_sqlite_schema(&conn)?;
        Ok(Self {
            inner: Mutex::new(ClientInner {
                conn,
                actor_user_id: user_id,
                sync_session: PeerSyncSession::new(),
                batch_depth: 0,
            }),
        })
    }

    pub fn create_project(&self, input: CreateProjectInput) -> Result<ProjectView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&input.workspace_id)?;
        let parent_id = parse_opt_uuid(input.parent_project_id.as_deref())?;
        let project_id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let last_key: Option<String> = tx
            .query_row(
                "SELECT sort_key FROM project_index WHERE workspace_id = ?1 ORDER BY sort_key DESC LIMIT 1",
                params![ws_id.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        let sort_key = fractional_index_between(last_key.as_deref(), None)?;

        let mut doc = ProjectDocument::new(
            project_id,
            ws_id,
            &input.name,
            &input.description,
            parent_id,
            &sort_key,
            &now,
        )?;
        if let Some(cat) = &input.created_at {
            doc.set_created_at(cat)?;
        }
        if let Some(uat) = &input.updated_at {
            doc.set_updated_at(uat)?;
        }
        for (srv, s) in &input.foreign_sync_ids {
            let val = serde_json::from_str(s).unwrap_or(serde_json::Value::String(s.clone()));
            doc.set_foreign_sync_id(srv, &val, &now)?;
        }
        let bytes = doc.save();

        save_local_document(&tx, project_id, ws_id, EntityType::Project, &bytes, true)?;
        reproject_workspace_projects(&tx, ws_id)?;
        let view = load_project_view(&tx, project_id)?;
        tx.commit()?;
        Ok(view)
    }

    pub fn update_project(&self, input: UpdateProjectInput) -> Result<ProjectView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&input.workspace_id)?;
        let project_id = parse_uuid(&input.project_id)?;
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let existing_bytes = load_local_document_bytes(&tx, project_id)?;
        let mut doc = ProjectDocument::from_bytes(&existing_bytes)?;

        if let Some(name) = &input.name {
            doc.set_name(name, &now)?;
        }
        if let Some(desc) = &input.description {
            doc.update_description(desc, &now)?;
        }
        if input.clear_parent_project {
            doc.set_parent_project_id(None, &now)?;
        } else if let Some(pid_str) = &input.parent_project_id {
            doc.set_parent_project_id(Some(parse_uuid(pid_str)?), &now)?;
        }
        if let Some(status_str) = &input.status {
            doc.set_status(ProjectStatus::parse(status_str), &now)?;
        }
        if let Some(prio) = input.priority {
            doc.set_priority(Some(prio), &now)?;
        }
        if let Some(sk) = &input.sort_key {
            doc.set_sort_key(sk, &now)?;
        }
        if let Some(cat) = &input.created_at {
            doc.set_created_at(cat)?;
        }
        if let Some(uat) = &input.updated_at {
            doc.set_updated_at(uat)?;
        }
        for (srv, s) in &input.foreign_sync_ids {
            let val = serde_json::from_str(s).unwrap_or(serde_json::Value::String(s.clone()));
            doc.set_foreign_sync_id(srv, &val, &now)?;
        }

        let bytes = doc.save();
        save_local_document(&tx, project_id, ws_id, EntityType::Project, &bytes, true)?;
        reproject_workspace_projects(&tx, ws_id)?;
        let view = load_project_view(&tx, project_id)?;
        tx.commit()?;
        Ok(view)
    }

    pub fn list_projects(
        &self,
        workspace_id: String,
        include_deleted: bool,
    ) -> Result<Vec<ProjectView>, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let sql = if include_deleted {
            "SELECT id FROM project_index WHERE workspace_id = ?1 ORDER BY sort_key ASC, id ASC"
        } else {
            "SELECT id FROM project_index WHERE workspace_id = ?1 AND deleted = 0 ORDER BY sort_key ASC, id ASC"
        };
        let mut stmt = guard.conn.prepare(sql)?;
        let ids: Vec<Uuid> = stmt
            .query_map(params![ws_id.to_string()], |row| {
                let s: String = row.get(0)?;
                Ok(Uuid::parse_str(&s).unwrap())
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            out.push(load_project_view(&guard.conn, id)?);
        }
        Ok(out)
    }

    pub fn create_task(&self, input: CreateTaskInput) -> Result<TaskView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let actor_id = guard.actor_user_id;
        let ws_id = parse_uuid(&input.workspace_id)?;
        let project_id = parse_opt_uuid(input.project_id.as_deref())?;
        let section_id = parse_opt_uuid(input.section_id.as_deref())?;
        let parent_task_id = parse_opt_uuid(input.parent_task_id.as_deref())?;
        let assignee_id = parse_opt_uuid(input.assignee_id.as_deref())?;
        let task_id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let last_key: Option<String> = match project_id {
            Some(pid) => tx
                .query_row(
                    "SELECT sort_key FROM task_index WHERE workspace_id = ?1 AND project_id = ?2 ORDER BY sort_key DESC LIMIT 1",
                    params![ws_id.to_string(), pid.to_string()],
                    |row| row.get(0),
                )
                .optional()?,
            None => tx
                .query_row(
                    "SELECT sort_key FROM task_index WHERE workspace_id = ?1 AND project_id IS NULL ORDER BY sort_key DESC LIMIT 1",
                    params![ws_id.to_string()],
                    |row| row.get(0),
                )
                .optional()?,
        };
        let sort_key = fractional_index_between(last_key.as_deref(), None)?;

        let mut doc = TaskDocument::new(
            task_id,
            ws_id,
            &input.title,
            &input.description,
            &sort_key,
            &now,
        )?;
        doc.set_creator_id(Some(actor_id), &now)?;
        if project_id.is_some() {
            doc.set_project_id(project_id, &now)?;
        }
        if section_id.is_some() {
            doc.set_section_id(section_id, &now)?;
        }
        if parent_task_id.is_some() {
            doc.set_parent_task_id(parent_task_id, &now)?;
        }
        if input.priority.is_some() {
            doc.set_priority(input.priority, &now)?;
        }
        if let Some(due_view) = &input.due {
            doc.set_due(Some(&due_from_view(due_view)), &now)?;
        } else if input.due_date.is_some() {
            doc.set_dates(None, input.due_date.as_deref(), None, &now)?;
        }
        if let Some(rec_json) = &input.recurrence {
            let rule = nyd_core::RecurrenceRule::from_json(rec_json)
                .map_err(|e| SdkError::InvalidInput(format!("invalid recurrence JSON: {e}")))?;
            doc.set_recurrence(Some(&rule), &now)?;
        }
        if let Some(dl_view) = &input.deadline {
            doc.set_deadline(Some(&deadline_from_view(dl_view)), &now)?;
        }
        if let Some(dur_view) = &input.duration {
            doc.set_duration(Some(&duration_from_view(dur_view)), &now)?;
        }
        if assignee_id.is_some() {
            doc.set_assignment(assignee_id, Some(actor_id), &now)?;
        }
        for label in &input.labels {
            doc.add_label(label, &now)?;
        }
        for (srv, s) in &input.foreign_sync_ids {
            let val = serde_json::from_str(s).unwrap_or(serde_json::Value::String(s.clone()));
            doc.set_foreign_sync_id(srv, &val, &now)?;
        }
        if let Some(url) = &input.url {
            doc.set_url(Some(url.as_str()), &now)?;
        }
        if let Some(cat) = &input.created_at {
            doc.set_created_at(cat)?;
        }
        if let Some(uat) = &input.updated_at {
            doc.set_updated_at(uat)?;
        }
        for (srv, s) in &input.foreign_sync_ids {
            let val = serde_json::from_str(s).unwrap_or(serde_json::Value::String(s.clone()));
            doc.set_foreign_sync_id(srv, &val, &now)?;
        }

        let bytes = doc.save();
        save_local_document(&tx, task_id, ws_id, EntityType::Task, &bytes, true)?;
        project_single_task(&tx, &doc)?;
        let view = load_task_view(&tx, task_id)?;
        tx.commit()?;
        Ok(view)
    }

    pub fn update_task(&self, input: UpdateTaskInput) -> Result<TaskView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let actor_id = guard.actor_user_id;
        let ws_id = parse_uuid(&input.workspace_id)?;
        let task_id = parse_uuid(&input.task_id)?;
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let existing_bytes = load_local_document_bytes(&tx, task_id)?;
        let mut doc = TaskDocument::from_bytes(&existing_bytes)?;

        if let Some(title) = &input.title {
            doc.set_title(title, &now)?;
        }
        if let Some(desc) = &input.description {
            doc.update_description(desc, &now)?;
        }
        if input.clear_project {
            doc.set_project_id(None, &now)?;
        } else if let Some(pid_str) = &input.project_id {
            doc.set_project_id(Some(parse_uuid(pid_str)?), &now)?;
        }
        if input.clear_section {
            doc.set_section_id(None, &now)?;
        } else if let Some(sid_str) = &input.section_id {
            doc.set_section_id(Some(parse_uuid(sid_str)?), &now)?;
        }
        let mut completed_copy: Option<TaskDocument> = None;
        let mut did_complete = false;

        if let Some(status_str) = &input.status {
            let status = TaskStatus::parse(status_str);
            let completed_at = if status == TaskStatus::Done {
                Some(now.as_str())
            } else {
                None
            };
            doc.set_status(status, completed_at, &now)?;
            if status == TaskStatus::Done {
                did_complete = true;
                if let nyd_core::TaskCompletionResult::Rescheduled { completed_copy: copy, .. } = doc.complete_task(Some(actor_id), &now)? {
                    completed_copy = copy.map(|b| *b);
                }
            }
        }
        if let Some(is_done) = input.is_completed {
            if is_done {
                if !did_complete {
                    if let nyd_core::TaskCompletionResult::Rescheduled { completed_copy: copy, .. } = doc.complete_task(Some(actor_id), &now)? {
                        completed_copy = copy.map(|b| *b);
                    }
                }
            } else {
                doc.set_completed(false, None, &now)?;
            }
        }
        if let Some(prio) = input.priority {
            doc.set_priority(Some(prio), &now)?;
        }
        if let Some(sk) = &input.sort_key {
            doc.set_sort_key(sk, &now)?;
        }
        if let Some(day_ord) = input.day_order {
            doc.set_day_order(Some(day_ord), &now)?;
        }
        if let Some(collapsed) = input.is_collapsed {
            doc.set_collapsed(collapsed, &now)?;
        }
        if input.assignee_id.is_some() || input.assigner_id.is_some() {
            let assignee_uid = parse_opt_uuid(input.assignee_id.as_deref())?;
            let assigner_uid = parse_opt_uuid(input.assigner_id.as_deref())?.or(Some(actor_id));
            doc.set_assignment(assignee_uid, assigner_uid, &now)?;
        }
        if let Some(due_view) = &input.due {
            doc.set_due(Some(&due_from_view(due_view)), &now)?;
        } else if let Some(due) = &input.due_date {
            let current = doc.state()?;
            doc.set_dates(
                current.start_date.as_deref(),
                Some(due.as_str()),
                current.deadline_date(),
                &now,
            )?;
        }
        if input.clear_recurrence {
            doc.set_recurrence(None, &now)?;
        } else if let Some(rec_json) = &input.recurrence {
            let rule = nyd_core::RecurrenceRule::from_json(rec_json)
                .map_err(|e| SdkError::InvalidInput(format!("invalid recurrence JSON: {e}")))?;
            doc.set_recurrence(Some(&rule), &now)?;
        }
        if let Some(dl_view) = &input.deadline {
            doc.set_deadline(Some(&deadline_from_view(dl_view)), &now)?;
        }
        if let Some(dur_view) = &input.duration {
            doc.set_duration(Some(&duration_from_view(dur_view)), &now)?;
        }
        if let Some(url) = &input.url {
            doc.set_url(Some(url.as_str()), &now)?;
        }
        for tag_str in &input.add_tags {
            doc.add_tag(parse_uuid(tag_str)?, &now)?;
        }
        for tag_str in &input.remove_tags {
            doc.remove_tag(parse_uuid(tag_str)?, &now)?;
        }
        for label in &input.add_labels {
            doc.add_label(label, &now)?;
        }
        for label in &input.remove_labels {
            doc.remove_label(label, &now)?;
        }
        for user_str in &input.add_assignees {
            doc.add_assignee(parse_uuid(user_str)?, &now)?;
        }
        for user_str in &input.remove_assignees {
            doc.remove_assignee(parse_uuid(user_str)?, &now)?;
        }
        if let Some(cat) = &input.created_at {
            doc.set_created_at(cat)?;
        }
        if let Some(uat) = &input.updated_at {
            doc.set_updated_at(uat)?;
        }
        for (srv, s) in &input.foreign_sync_ids {
            let val = serde_json::from_str(s).unwrap_or(serde_json::Value::String(s.clone()));
            doc.set_foreign_sync_id(srv, &val, &now)?;
        }

        let bytes = doc.save();
        save_local_document(&tx, task_id, ws_id, EntityType::Task, &bytes, true)?;
        project_single_task(&tx, &doc)?;
        let view = load_task_view(&tx, task_id)?;

        if let Some(mut copy_doc) = completed_copy {
            let copy_id = copy_doc.id()?;
            let copy_bytes = copy_doc.save();
            save_local_document(&tx, copy_id, ws_id, EntityType::Task, &copy_bytes, true)?;
            project_single_task(&tx, &copy_doc)?;
        }

        tx.commit()?;
        Ok(view)
    }

    pub fn splice_task_description(
        &self,
        workspace_id: String,
        task_id: String,
        start_char: u32,
        delete_chars: i32,
        insert_text: String,
    ) -> Result<TaskView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let tid = parse_uuid(&task_id)?;
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let existing_bytes = load_local_document_bytes(&tx, tid)?;
        let mut doc = TaskDocument::from_bytes(&existing_bytes)?;
        doc.splice_description(
            start_char as usize,
            delete_chars as isize,
            &insert_text,
            &now,
        )?;
        let bytes = doc.save();
        save_local_document(&tx, tid, ws_id, EntityType::Task, &bytes, true)?;
        project_single_task(&tx, &doc)?;
        let view = load_task_view(&tx, tid)?;
        tx.commit()?;
        Ok(view)
    }

    pub fn reorder_task(
        &self,
        workspace_id: String,
        task_id: String,
        after_task_id: Option<String>,
        before_task_id: Option<String>,
    ) -> Result<TaskView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let tid = parse_uuid(&task_id)?;
        let after_id = parse_opt_uuid(after_task_id.as_deref())?;
        let before_id = parse_opt_uuid(before_task_id.as_deref())?;
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let prev_key = match after_id {
            Some(id) => Some(load_task_sort_key(&tx, id)?),
            None => None,
        };
        let next_key = match before_id {
            Some(id) => Some(load_task_sort_key(&tx, id)?),
            None => None,
        };
        let new_sort_key = fractional_index_between(prev_key.as_deref(), next_key.as_deref())?;

        let existing_bytes = load_local_document_bytes(&tx, tid)?;
        let mut doc = TaskDocument::from_bytes(&existing_bytes)?;
        doc.set_sort_key(&new_sort_key, &now)?;
        let bytes = doc.save();
        save_local_document(&tx, tid, ws_id, EntityType::Task, &bytes, true)?;
        project_single_task(&tx, &doc)?;
        let view = load_task_view(&tx, tid)?;
        tx.commit()?;
        Ok(view)
    }

    pub fn delete_task(
        &self,
        workspace_id: String,
        task_id: String,
        reason: Option<String>,
    ) -> Result<TaskView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let actor_id = guard.actor_user_id;
        let ws_id = parse_uuid(&workspace_id)?;
        let tid = parse_uuid(&task_id)?;
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let existing_bytes = load_local_document_bytes(&tx, tid)?;
        let mut doc = TaskDocument::from_bytes(&existing_bytes)?;
        doc.delete_task(actor_id, reason.as_deref(), &now)?;
        let bytes = doc.save();
        save_local_document(&tx, tid, ws_id, EntityType::Task, &bytes, true)?;
        project_single_task(&tx, &doc)?;
        let view = load_task_view(&tx, tid)?;
        tx.commit()?;
        Ok(view)
    }

    pub fn restore_task(&self, workspace_id: String, task_id: String) -> Result<TaskView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let tid = parse_uuid(&task_id)?;
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let existing_bytes = load_local_document_bytes(&tx, tid)?;
        let mut doc = TaskDocument::from_bytes(&existing_bytes)?;
        doc.restore_task(&now)?;
        let bytes = doc.save();
        save_local_document(&tx, tid, ws_id, EntityType::Task, &bytes, true)?;
        project_single_task(&tx, &doc)?;
        let view = load_task_view(&tx, tid)?;
        tx.commit()?;
        Ok(view)
    }

    pub fn get_task(&self, workspace_id: String, task_id: String) -> Result<TaskView, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let t_id = parse_uuid(&task_id)?;
        let exists: Option<String> = guard
            .conn
            .query_row(
                "SELECT id FROM task_index WHERE id = ?1 AND workspace_id = ?2",
                params![t_id.to_string(), ws_id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Err(SdkError::NotFound(format!("task '{task_id}' not found in workspace '{workspace_id}'")));
        }
        load_task_view(&guard.conn, t_id)
    }

    pub fn resolve_task_id(&self, workspace_id: String, prefix_or_id: String) -> Result<String, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let clean = prefix_or_id.trim();

        if let Ok(exact_uuid) = Uuid::parse_str(clean) {
            let found: Option<String> = guard
                .conn
                .query_row(
                    "SELECT id FROM task_index WHERE id = ?1 AND workspace_id = ?2",
                    params![exact_uuid.to_string(), ws_id.to_string()],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(id) = found {
                return Ok(id);
            }
        }

        let mut stmt = guard.conn.prepare(
            "SELECT id FROM task_index WHERE workspace_id = ?1 AND id LIKE ?2 || '%' LIMIT 10",
        )?;
        let matches: Vec<String> = stmt
            .query_map(params![ws_id.to_string(), clean], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;

        if matches.is_empty() {
            return Err(SdkError::NotFound(format!("No task found matching prefix '{clean}'")));
        }
        if matches.len() > 1 {
            return Err(SdkError::Database(format!(
                "Task prefix '{clean}' is ambiguous (matches: {})",
                matches.join(", ")
            )));
        }
        Ok(matches[0].clone())
    }

    pub fn get_project(&self, workspace_id: String, project_id: String) -> Result<ProjectView, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let p_id = parse_uuid(&project_id)?;
        let exists: Option<String> = guard
            .conn
            .query_row(
                "SELECT id FROM project_index WHERE id = ?1 AND workspace_id = ?2",
                params![p_id.to_string(), ws_id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Err(SdkError::NotFound(format!("project '{project_id}' not found in workspace '{workspace_id}'")));
        }
        load_project_view(&guard.conn, p_id)
    }

    pub fn resolve_project_id(&self, workspace_id: String, prefix_or_name: String) -> Result<String, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let clean = prefix_or_name.trim();

        if let Ok(exact_uuid) = Uuid::parse_str(clean) {
            let found: Option<String> = guard
                .conn
                .query_row(
                    "SELECT id FROM project_index WHERE id = ?1 AND workspace_id = ?2",
                    params![exact_uuid.to_string(), ws_id.to_string()],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(id) = found {
                return Ok(id);
            }
        }

        let mut stmt = guard.conn.prepare(
            "SELECT id FROM project_index WHERE workspace_id = ?1 AND (id LIKE ?2 || '%' OR lower(name) = lower(?2)) AND deleted = 0 LIMIT 10",
        )?;
        let matches: Vec<String> = stmt
            .query_map(params![ws_id.to_string(), clean], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;

        if matches.is_empty() {
            return Err(SdkError::NotFound(format!("No project found matching '{clean}'")));
        }
        if matches.len() > 1 {
            return Err(SdkError::Database(format!(
                "Project identifier '{clean}' is ambiguous (matches: {})",
                matches.join(", ")
            )));
        }
        Ok(matches[0].clone())
    }

    pub fn list_workspaces(&self) -> Result<Vec<String>, SdkError> {
        let guard = self.inner.lock().unwrap();
        let mut stmt = guard.conn.prepare(
            "SELECT DISTINCT workspace_id FROM local_documents
             UNION
             SELECT workspace_id FROM workspace_sync_state
             ORDER BY workspace_id ASC",
        )?;
        let list: Vec<String> = stmt.query_map([], |r| r.get(0))?.collect::<Result<Vec<_>, _>>()?;
        Ok(list)
    }

    pub fn query_tasks(&self, filter: TaskFilter) -> Result<Vec<TaskView>, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&filter.workspace_id)?;

        let trimmed_filter = filter
            .filter
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let parsed_expr = trimmed_filter.map(parse_filter).transpose()?;

        // Automatic CTE pruning when the filter AST narrows to a single project or project subtree
        if let Some(ref expr) = parsed_expr {
            if let Some((proj_ref, include_descendants)) = extract_project_pruning_hint(expr) {
                if let Some(root_proj_id) = resolve_project_ref(&guard.conn, ws_id, &proj_ref)? {
                    let sql = if include_descendants {
                        "WITH RECURSIVE descendants(id) AS (
                            SELECT id FROM project_index WHERE id = ?2 AND workspace_id = ?1 AND deleted = 0
                            UNION ALL
                            SELECT p.id FROM project_index p
                            JOIN descendants d ON p.effective_parent_id = d.id
                            WHERE p.workspace_id = ?1 AND p.deleted = 0
                        )
                        SELECT id FROM task_index
                        WHERE workspace_id = ?1
                          AND project_id IN (SELECT id FROM descendants)
                          AND (?3 = 1 OR deleted = 0)
                        ORDER BY sort_key ASC, id ASC"
                    } else {
                        "SELECT id FROM task_index
                        WHERE workspace_id = ?1
                          AND project_id = ?2
                          AND (?3 = 1 OR deleted = 0)
                        ORDER BY sort_key ASC, id ASC"
                    };
                    let mut stmt = guard.conn.prepare(sql)?;
                    let ids: Vec<Uuid> = stmt
                        .query_map(
                            params![
                                ws_id.to_string(),
                                root_proj_id.to_string(),
                                i32::from(filter.include_deleted)
                            ],
                            |row| {
                                let s: String = row.get(0)?;
                                Ok(Uuid::parse_str(&s).unwrap())
                            },
                        )?
                        .collect::<Result<Vec<_>, _>>()?;
                    let tasks = load_tasks_by_ids(&guard.conn, ids)?;
                    return Self::apply_parsed_filter(&guard.conn, ws_id, tasks, Some(expr));
                }
            }
        }

        let mut stmt = guard.conn.prepare(
            "SELECT id FROM task_index
             WHERE workspace_id = ?1
               AND (?2 = 1 OR deleted = 0)
             ORDER BY sort_key ASC, id ASC",
        )?;
        let ids: Vec<Uuid> = stmt
            .query_map(
                params![ws_id.to_string(), i32::from(filter.include_deleted)],
                |row| {
                    let s: String = row.get(0)?;
                    Ok(Uuid::parse_str(&s).unwrap())
                },
            )?
            .collect::<Result<Vec<_>, _>>()?;

        let tasks = load_tasks_by_ids(&guard.conn, ids)?;
        Self::apply_parsed_filter(&guard.conn, ws_id, tasks, parsed_expr.as_ref())
    }

    pub fn filter_tasks(
        &self,
        workspace_id: String,
        filter: String,
    ) -> Result<Vec<TaskView>, SdkError> {
        self.query_tasks(TaskFilter {
            workspace_id,
            filter: Some(filter),
            ..Default::default()
        })
    }

    pub fn list_saved_filters(&self, workspace_id: String) -> Result<Vec<SavedFilterView>, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let mut filters = list_saved_filters(&guard.conn, ws_id)?;
        if !filters.is_empty() {
            Self::populate_filter_counts(&guard.conn, ws_id, &mut filters)?;
        }
        Ok(filters)
    }

    pub fn create_saved_filter(
        &self,
        workspace_id: String,
        name: String,
        query: String,
        color: Option<String>,
    ) -> Result<SavedFilterView, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() {
            return Err(SdkError::InvalidInput("filter name cannot be empty".into()));
        }
        parse_filter(&query)?;
        let last_key = get_last_saved_filter_sort_key(&guard.conn, &ws_id.to_string())?;
        let sort_key = fractional_index_between(last_key.as_deref(), None)?;
        let now = Utc::now().to_rfc3339();
        let mut view = SavedFilterView {
            id: Uuid::new_v4().to_string(),
            workspace_id: ws_id.to_string(),
            name: trimmed_name.to_string(),
            query: query.trim().to_string(),
            color,
            sort_key,
            task_count: 0,
            created_at: now.clone(),
            updated_at: now,
        };
        insert_saved_filter(&guard.conn, &view)?;
        Self::populate_filter_counts(&guard.conn, ws_id, std::slice::from_mut(&mut view))?;
        Ok(view)
    }

    pub fn update_saved_filter(
        &self,
        workspace_id: String,
        filter_id: String,
        name: Option<String>,
        query: Option<String>,
        color: Option<String>,
    ) -> Result<SavedFilterView, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let fid = parse_uuid(&filter_id)?;
        if let Some(ref q) = query {
            parse_filter(q)?;
        }
        let now = Utc::now().to_rfc3339();
        let mut view = update_saved_filter_row(
            &guard.conn,
            &ws_id.to_string(),
            &fid.to_string(),
            name.as_deref().map(str::trim),
            query.as_deref().map(str::trim),
            color.as_deref().map(Some),
            None,
            &now,
        )?;
        Self::populate_filter_counts(&guard.conn, ws_id, std::slice::from_mut(&mut view))?;
        Ok(view)
    }

    pub fn reorder_saved_filter(
        &self,
        workspace_id: String,
        filter_id: String,
        sort_key: String,
    ) -> Result<SavedFilterView, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let fid = parse_uuid(&filter_id)?;
        let now = Utc::now().to_rfc3339();
        let mut view = update_saved_filter_row(
            &guard.conn,
            &ws_id.to_string(),
            &fid.to_string(),
            None,
            None,
            None,
            Some(sort_key.trim()),
            &now,
        )?;
        Self::populate_filter_counts(&guard.conn, ws_id, std::slice::from_mut(&mut view))?;
        Ok(view)
    }

    pub fn delete_saved_filter(
        &self,
        workspace_id: String,
        filter_id: String,
    ) -> Result<bool, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let fid = parse_uuid(&filter_id)?;
        delete_saved_filter_row(&guard.conn, &ws_id.to_string(), &fid.to_string())
    }

    pub fn count_filters(
        &self,
        workspace_id: String,
        queries: Vec<String>,
    ) -> Result<Vec<u32>, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let query_refs: Vec<&str> = queries.iter().map(String::as_str).collect();
        Self::count_open_tasks_for_queries(&guard.conn, ws_id, &query_refs)
    }

    /// Instant offline full-text search using SQLite FTS5.
    pub fn search_tasks(
        &self,
        workspace_id: String,
        query: String,
    ) -> Result<Vec<TaskView>, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let mut stmt = guard.conn.prepare(
            "SELECT t.id
             FROM task_fts f
             JOIN task_index t ON t.id = f.task_id
             WHERE t.workspace_id = ?1
               AND t.deleted = 0
               AND task_fts MATCH ?2
             ORDER BY rank",
        )?;
        let ids: Vec<Uuid> = stmt
            .query_map(params![ws_id.to_string(), query], |row| {
                let s: String = row.get(0)?;
                Ok(Uuid::parse_str(&s).unwrap())
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            out.push(load_task_view(&guard.conn, id)?);
        }
        Ok(out)
    }

    pub fn delete_project(
        &self,
        workspace_id: String,
        project_id: String,
        reason: Option<String>,
    ) -> Result<ProjectView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let actor_id = guard.actor_user_id;
        let ws_id = parse_uuid(&workspace_id)?;
        let pid = parse_uuid(&project_id)?;
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let existing_bytes = load_local_document_bytes(&tx, pid)?;
        let mut doc = ProjectDocument::from_bytes(&existing_bytes)?;
        doc.delete_project(actor_id, reason.as_deref(), &now)?;
        let bytes = doc.save();
        save_local_document(&tx, pid, ws_id, EntityType::Project, &bytes, true)?;
        reproject_workspace_projects(&tx, ws_id)?;
        let view = load_project_view(&tx, pid)?;
        tx.commit()?;
        Ok(view)
    }

    pub fn restore_project(
        &self,
        workspace_id: String,
        project_id: String,
    ) -> Result<ProjectView, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let pid = parse_uuid(&project_id)?;
        let now = Utc::now().to_rfc3339();

        let tx = guard.conn.savepoint()?;
        let existing_bytes = load_local_document_bytes(&tx, pid)?;
        let mut doc = ProjectDocument::from_bytes(&existing_bytes)?;
        doc.restore_project(&now)?;
        let bytes = doc.save();
        save_local_document(&tx, pid, ws_id, EntityType::Project, &bytes, true)?;
        reproject_workspace_projects(&tx, ws_id)?;
        let view = load_project_view(&tx, pid)?;
        tx.commit()?;
        Ok(view)
    }

    pub fn actor_user_id(&self) -> String {
        self.inner.lock().unwrap().actor_user_id.to_string()
    }

    pub fn last_seen_workspace_seq(&self, workspace_id: String) -> Result<u64, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let seq: u64 = guard
            .conn
            .query_row(
                "SELECT last_seen_workspace_seq FROM workspace_sync_state WHERE workspace_id = ?1",
                params![ws_id.to_string()],
                |row| row.get::<_, i64>(0).map(|v| v as u64),
            )
            .optional()?
            .unwrap_or(0);
        Ok(seq)
    }

    pub fn advance_workspace_seq(&self, workspace_id: String, seq: u64) -> Result<(), SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        advance_workspace_seq(&guard.conn, ws_id, seq)?;
        Ok(())
    }

    pub fn dirty_document_count(&self, workspace_id: String) -> Result<u32, SdkError> {
        let guard = self.inner.lock().unwrap();
        let ws_id = parse_uuid(&workspace_id)?;
        let count: i64 = guard.conn.query_row(
            "SELECT COUNT(*) FROM local_documents WHERE workspace_id = ?1 AND dirty = 1",
            params![ws_id.to_string()],
            |row| row.get(0),
        )?;
        Ok(count as u32)
    }

    pub fn build_client_hello_json(&self, workspace_id: String) -> Result<String, SdkError> {
        let ws_id = parse_uuid(&workspace_id)?;
        let msg = self.build_client_hello(ws_id)?;
        serde_json::to_string(&msg).map_err(|e| SdkError::Sync(e.to_string()))
    }

    pub fn generate_doc_sync_frame_json(
        &self,
        workspace_id: String,
        document_id: String,
        entity_type: String,
    ) -> Result<Option<String>, SdkError> {
        let ws_id = parse_uuid(&workspace_id)?;
        let doc_id = parse_uuid(&document_id)?;
        let et = EntityType::parse(&entity_type)?;
        let frame = self.generate_doc_sync_frame(ws_id, doc_id, et)?;
        frame
            .map(|f| serde_json::to_string(&f).map_err(|e| SdkError::Sync(e.to_string())))
            .transpose()
    }

    pub fn receive_server_frame_json(
        &self,
        frame_json: String,
    ) -> Result<Option<String>, SdkError> {
        let frame: SyncWireMessage =
            serde_json::from_str(&frame_json).map_err(|e| SdkError::Sync(e.to_string()))?;
        let reply = self.receive_server_frame(&frame)?;
        reply
            .map(|r| serde_json::to_string(&r).map_err(|e| SdkError::Sync(e.to_string())))
            .transpose()
    }

    pub fn find_by_foreign_sync_id(
        &self,
        workspace_id: String,
        entity_type: String,
        service: String,
        foreign_id: String,
    ) -> Result<Option<String>, SdkError> {
        let guard = self.inner.lock().unwrap();
        sqlite::find_by_foreign_sync_id(
            &guard.conn,
            &workspace_id,
            &entity_type,
            &service,
            &foreign_id,
        )
    }

    pub fn get_import_mapping(
        &self,
        workspace_id: String,
        entity_type: String,
        external_id: String,
    ) -> Result<Option<String>, SdkError> {
        let guard = self.inner.lock().unwrap();
        sqlite::find_by_foreign_sync_id(
            &guard.conn,
            &workspace_id,
            &entity_type,
            "todoist",
            &external_id,
        )
    }

    pub fn set_import_mapping(
        &self,
        workspace_id: String,
        entity_type: String,
        external_id: String,
        nyd_id: String,
    ) -> Result<(), SdkError> {
        let guard = self.inner.lock().unwrap();
        let now = Utc::now().to_rfc3339();
        guard.conn.execute(
            "INSERT INTO entity_foreign_ids (
                workspace_id, entity_type, service, foreign_id, entity_id, raw_json, updated_at
             ) VALUES (?1, ?2, 'todoist', ?3, ?4, ?3, ?5)
             ON CONFLICT(workspace_id, entity_type, service, foreign_id) DO UPDATE SET
                 entity_id = excluded.entity_id,
                 raw_json = excluded.raw_json,
                 updated_at = excluded.updated_at",
            params![workspace_id, entity_type, external_id, nyd_id, now],
        )?;
        Ok(())
    }

    pub fn load_import_mappings(
        &self,
        workspace_id: String,
    ) -> Result<Vec<ImportMappingEntry>, SdkError> {
        let guard = self.inner.lock().unwrap();
        let mut stmt = guard.conn.prepare(
            "SELECT entity_type, foreign_id, entity_id FROM entity_foreign_ids WHERE workspace_id = ?1 AND service = 'todoist'",
        )?;
        let rows = stmt
            .query_map(params![workspace_id], |row| {
                Ok(ImportMappingEntry {
                    entity_type: row.get(0)?,
                    external_id: row.get(1)?,
                    nyd_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}

impl NydClient {
    /// Builds the Tier-1 `ClientHello` sync frame containing the client's last seen `workspace_seq`
    /// and all locally dirty document IDs.
    pub fn build_client_hello(&self, workspace_id: Uuid) -> Result<SyncWireMessage, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        guard.sync_session = PeerSyncSession::new();
        let last_seq: u64 = guard
            .conn
            .query_row(
                "SELECT last_seen_workspace_seq FROM workspace_sync_state WHERE workspace_id = ?1",
                params![workspace_id.to_string()],
                |row| row.get::<_, i64>(0).map(|v| v as u64),
            )
            .optional()?
            .unwrap_or(0);

        let mut stmt = guard.conn.prepare(
            "SELECT id, entity_type FROM local_documents WHERE workspace_id = ?1 AND dirty = 1",
        )?;
        let dirty_documents = stmt
            .query_map(params![workspace_id.to_string()], |row| {
                let id_str: String = row.get(0)?;
                let et_str: String = row.get(1)?;
                Ok(DirtyDocRef {
                    document_id: Uuid::parse_str(&id_str).unwrap(),
                    entity_type: EntityType::parse(&et_str).unwrap(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(SyncWireMessage::ClientHello {
            workspace_id,
            last_seen_workspace_seq: last_seq,
            dirty_documents,
        })
    }

    /// Generates an outgoing `DocSyncFrame` for `document_id` if the local Automerge sync session
    /// has changes or heads to send.
    pub fn generate_doc_sync_frame(
        &self,
        workspace_id: Uuid,
        document_id: Uuid,
        entity_type: EntityType,
    ) -> Result<Option<SyncWireMessage>, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        let existing_bytes: Option<Vec<u8>> = guard
            .conn
            .query_row(
                "SELECT automerge_bytes FROM local_documents WHERE id = ?1",
                params![document_id.to_string()],
                |row| row.get(0),
            )
            .optional()?;

        let mut doc = match existing_bytes {
            Some(b) => AutoCommit::load(&b).map_err(nyd_core::CoreError::from)?,
            None => AutoCommit::new(),
        };

        Ok(guard
            .sync_session
            .generate_sync_frame(workspace_id, document_id, entity_type, &mut doc, None))
    }

    /// Receives a `DocSyncFrame` or `DocSyncAck` from the server, merges any incoming Automerge
    /// changes into `local_documents`, and synchronously updates the local SQLite projections.
    pub fn receive_server_frame(
        &self,
        frame: &SyncWireMessage,
    ) -> Result<Option<SyncWireMessage>, SdkError> {
        let mut guard = self.inner.lock().unwrap();
        match frame {
            SyncWireMessage::DocSyncFrame {
                workspace_id,
                document_id,
                entity_type,
                sync_message_b64,
                server_workspace_seq,
            } => {
                let existing_row: Option<(Vec<u8>, i32)> = guard
                    .conn
                    .query_row(
                        "SELECT automerge_bytes, dirty FROM local_documents WHERE id = ?1",
                        params![document_id.to_string()],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()?;

                let (mut doc, was_dirty) = match existing_row {
                    Some((b, d)) => (
                        AutoCommit::load(&b).map_err(nyd_core::CoreError::from)?,
                        d != 0,
                    ),
                    None => (AutoCommit::new(), false),
                };

                let changed = guard.sync_session.receive_sync_frame(
                    *workspace_id,
                    *document_id,
                    *entity_type,
                    &mut doc,
                    sync_message_b64,
                    true,
                )?;

                let reply = guard.sync_session.generate_sync_frame(
                    *workspace_id,
                    *document_id,
                    *entity_type,
                    &mut doc,
                    None,
                );

                let keep_dirty = was_dirty && reply.is_some();

                if changed {
                    let bytes = doc.save();
                    let tx = guard.conn.savepoint()?;
                    save_local_document(
                        &tx,
                        *document_id,
                        *workspace_id,
                        *entity_type,
                        &bytes,
                        keep_dirty,
                    )?;
                    match entity_type {
                        EntityType::Project => reproject_workspace_projects(&tx, *workspace_id)?,
                        EntityType::Task => {
                            let task_doc = TaskDocument::from_bytes(&bytes)?;
                            project_single_task(&tx, &task_doc)?;
                        }
                        _ => {}
                    }
                    if let Some(seq) = server_workspace_seq {
                        advance_workspace_seq(&tx, *workspace_id, *seq)?;
                    }
                    tx.commit()?;
                } else {
                    let tx = guard.conn.savepoint()?;
                    if was_dirty && reply.is_none() {
                        tx.execute(
                            "UPDATE local_documents SET dirty = 0 WHERE id = ?1",
                            params![document_id.to_string()],
                        )?;
                    }
                    if let Some(seq) = server_workspace_seq {
                        advance_workspace_seq(&tx, *workspace_id, *seq)?;
                    }
                    tx.commit()?;
                }

                Ok(reply)
            }
            SyncWireMessage::DocSyncAck {
                workspace_id,
                document_id,
                server_workspace_seq,
            } => {
                let tx = guard.conn.savepoint()?;
                tx.execute(
                    "UPDATE local_documents SET dirty = 0 WHERE id = ?1",
                    params![document_id.to_string()],
                )?;
                advance_workspace_seq(&tx, *workspace_id, *server_workspace_seq)?;
                tx.commit()?;
                Ok(None)
            }
            SyncWireMessage::ServerDeltaCatalog {
                workspace_id,
                server_workspace_seq,
                active_documents,
            } => {
                if active_documents.is_empty() && *server_workspace_seq < (i64::MAX as u64) {
                    let tx = guard.conn.savepoint()?;
                    advance_workspace_seq(&tx, *workspace_id, *server_workspace_seq)?;
                    tx.commit()?;
                }
                Ok(None)
            }
            _ => Ok(None),
        }
    }
}

impl NydClient {
    fn count_open_tasks_for_queries(
        conn: &Connection,
        ws_id: Uuid,
        queries: &[&str],
    ) -> Result<Vec<u32>, SdkError> {
        if queries.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = conn.prepare(
            "SELECT id FROM task_index
             WHERE workspace_id = ?1 AND deleted = 0 AND is_completed = 0",
        )?;
        let ids: Vec<Uuid> = stmt
            .query_map(params![ws_id.to_string()], |row| {
                let s: String = row.get(0)?;
                Ok(Uuid::parse_str(&s).unwrap())
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut open_tasks: Vec<nyd_core::TaskView> = Vec::with_capacity(ids.len());
        for id in ids {
            open_tasks.push(load_task_view(conn, id)?.into());
        }
        let projects: Vec<nyd_core::ProjectView> = load_workspace_projects(conn, ws_id)?
            .into_iter()
            .map(Into::into)
            .collect();
        let local_tz_minutes = chrono::Local::now().offset().local_minus_utc() / 60;
        let ctx = FilterContext::new(&projects, Utc::now()).with_tz_offset(local_tz_minutes);
        Ok(queries
            .iter()
            .map(|q| match parse_filter(q) {
                Ok(expr) => open_tasks
                    .iter()
                    .filter(|t| evaluate_filter(&expr, t, &ctx).unwrap_or(false))
                    .count() as u32,
                Err(_) => 0,
            })
            .collect())
    }

    fn populate_filter_counts(
        conn: &Connection,
        ws_id: Uuid,
        filters: &mut [SavedFilterView],
    ) -> Result<(), SdkError> {
        let queries: Vec<&str> = filters.iter().map(|f| f.query.as_str()).collect();
        let counts = Self::count_open_tasks_for_queries(conn, ws_id, &queries)?;
        for (f, c) in filters.iter_mut().zip(counts) {
            f.task_count = c;
        }
        Ok(())
    }

    fn apply_parsed_filter(
        conn: &Connection,
        ws_id: Uuid,
        tasks: Vec<TaskView>,
        parsed_expr: Option<&FilterExpr>,
    ) -> Result<Vec<TaskView>, SdkError> {
        let Some(expr) = parsed_expr else {
            return Ok(tasks);
        };
        let projects: Vec<nyd_core::ProjectView> = load_workspace_projects(conn, ws_id)?
            .into_iter()
            .map(Into::into)
            .collect();
        let local_tz_minutes = chrono::Local::now().offset().local_minus_utc() / 60;
        let ctx = FilterContext::new(&projects, Utc::now()).with_tz_offset(local_tz_minutes);
        let mut out = Vec::with_capacity(tasks.len());
        for t in tasks {
            let core_task: nyd_core::TaskView = t.clone().into();
            if evaluate_filter(expr, &core_task, &ctx)? {
                out.push(t);
            }
        }
        Ok(out)
    }
}

fn extract_project_pruning_hint(expr: &FilterExpr) -> Option<(String, bool)> {
    match expr {
        FilterExpr::FieldMatch {
            field: FieldKey::Project,
            values,
        } if values.len() == 1 => Some((values[0].clone(), false)),
        FilterExpr::FieldMatch {
            field: FieldKey::Projects,
            values,
        } if values.len() == 1 => Some((values[0].clone(), true)),
        FilterExpr::And(items) => items.iter().find_map(extract_project_pruning_hint),
        _ => None,
    }
}

fn resolve_project_ref(
    conn: &Connection,
    ws_id: Uuid,
    proj_ref: &str,
) -> Result<Option<Uuid>, SdkError> {
    if let Ok(uid) = Uuid::parse_str(proj_ref) {
        return Ok(Some(uid));
    }
    let id_str: Option<String> = conn
        .query_row(
            "SELECT id FROM project_index
             WHERE workspace_id = ?1 AND lower(name) = lower(?2) AND deleted = 0
             LIMIT 1",
            params![ws_id.to_string(), proj_ref],
            |row| row.get(0),
        )
        .optional()?;
    Ok(id_str.and_then(|s| Uuid::parse_str(&s).ok()))
}

impl nyd_core::SyncEntityStore for NydClient {
    fn find_by_foreign_id(
        &self,
        workspace_id: &str,
        entity_type: &str,
        service: &str,
        foreign_id: &str,
    ) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
        self.find_by_foreign_sync_id(
            workspace_id.to_string(),
            entity_type.to_string(),
            service.to_string(),
            foreign_id.to_string(),
        )
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
    }

    fn create_project(
        &self,
        input: nyd_core::CreateProjectInput,
    ) -> Result<nyd_core::ProjectView, Box<dyn std::error::Error + Send + Sync>> {
        let sdk_input = crate::types::CreateProjectInput::from(input);
        let sdk_view = NydClient::create_project(self, sdk_input)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        Ok(sdk_view.into())
    }

    fn update_project(
        &self,
        input: nyd_core::UpdateProjectInput,
    ) -> Result<nyd_core::ProjectView, Box<dyn std::error::Error + Send + Sync>> {
        let sdk_input = crate::types::UpdateProjectInput::from(input);
        let sdk_view = NydClient::update_project(self, sdk_input)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        Ok(sdk_view.into())
    }

    fn create_task(
        &self,
        input: nyd_core::CreateTaskInput,
    ) -> Result<nyd_core::TaskView, Box<dyn std::error::Error + Send + Sync>> {
        let sdk_input = crate::types::CreateTaskInput::from(input);
        let sdk_view = NydClient::create_task(self, sdk_input)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        Ok(sdk_view.into())
    }

    fn update_task(
        &self,
        input: nyd_core::UpdateTaskInput,
    ) -> Result<nyd_core::TaskView, Box<dyn std::error::Error + Send + Sync>> {
        let sdk_input = crate::types::UpdateTaskInput::from(input);
        let sdk_view = NydClient::update_task(self, sdk_input)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        Ok(sdk_view.into())
    }

    fn list_projects(
        &self,
        workspace_id: &str,
    ) -> Result<Vec<nyd_core::ProjectView>, Box<dyn std::error::Error + Send + Sync>> {
        let sdk_views = NydClient::list_projects(self, workspace_id.to_string(), true)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        Ok(sdk_views.into_iter().map(Into::into).collect())
    }

    fn query_tasks(
        &self,
        workspace_id: &str,
        project_id: Option<&str>,
        include_completed: bool,
    ) -> Result<Vec<nyd_core::TaskView>, Box<dyn std::error::Error + Send + Sync>> {
        let filter = crate::types::TaskFilter {
            workspace_id: workspace_id.to_string(),
            include_deleted: false,
            filter: project_id.map(|p| format!("projects:`{p}`")),
        };
        let mut sdk_tasks = NydClient::query_tasks(self, filter)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        if !include_completed {
            sdk_tasks.retain(|t| !t.is_completed && !t.deleted);
        }
        Ok(sdk_tasks.into_iter().map(Into::into).collect())
    }

    fn begin_batch(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let guard = self.inner.lock().unwrap();
        let mut guard = guard;
        if guard.batch_depth == 0 {
            guard
                .conn
                .execute_batch("BEGIN IMMEDIATE;")
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        }
        guard.batch_depth += 1;
        Ok(())
    }

    fn commit_batch(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut guard = self.inner.lock().unwrap();
        if guard.batch_depth == 0 {
            return Ok(());
        }
        guard.batch_depth -= 1;
        if guard.batch_depth == 0 {
            guard
                .conn
                .execute_batch("COMMIT;")
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        }
        Ok(())
    }

    fn rollback_batch(&self) {
        let mut guard = self.inner.lock().unwrap();
        if guard.batch_depth > 0 {
            guard.batch_depth = 0;
            let _ = guard.conn.execute_batch("ROLLBACK;");
        }
    }
}
