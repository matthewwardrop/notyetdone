use std::collections::HashMap;
use chrono::Utc;
use uuid::Uuid;

use crate::db::{self, TxGuard};
use crate::{
    fractional_index_between, EntityType,
    GqlWorkspaceEvent, ProjectDocument,
    ProjectStatus, ProjectView, RestWorkspaceView,
    ServerError, TaskDocument,
    TaskView, UserView, WorkspaceRole,
};
use nyd_core::{
    CreateProjectInput, CreateTaskInput, TaskCompletionResult, TaskStatus, UpdateProjectInput,
    UpdateTaskInput,
};

use super::projection::{load_server_project_view, load_server_task_view, persist_and_project_document};
use super::workspaces::get_member_role_tx;
use super::ServerStore;

impl ServerStore {
    pub fn command_create_task(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        project_id: Option<Uuid>,
        title: &str,
        description: &str,
        priority: Option<i16>,
    ) -> Result<TaskView, ServerError> {
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, workspace_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot create tasks".into()));
        }

        let last_key = db::get_last_task_sort_key(&mut tx, &workspace_id.to_string())?;
        let sort_key = fractional_index_between(last_key.as_deref(), None)?;
        let task_id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        let mut doc = TaskDocument::new(task_id, workspace_id, title, description, &sort_key, &now)?;
        doc.set_creator_id(Some(actor_id), &now)?;
        if project_id.is_some() {
            doc.set_project_id(project_id, &now)?;
        }
        if priority.is_some() {
            doc.set_priority(priority, &now)?;
        }

        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, workspace_id, task_id, EntityType::Task, &bytes)?;
        let view = load_server_task_view(&mut tx, task_id)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: workspace_id.to_string(),
            event_type: "TASK_CREATED".into(),
            entity_id: Some(task_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(view)
    }

    pub fn command_update_task(
        &self,
        actor_id: Uuid,
        input: UpdateTaskInput,
    ) -> Result<TaskView, ServerError> {
        let mut conn = self.conn()?;
        let ws_id = Uuid::parse_str(&input.workspace_id)
            .map_err(|e| ServerError::BadRequest(e.to_string()))?;
        let task_id =
            Uuid::parse_str(&input.task_id).map_err(|e| ServerError::BadRequest(e.to_string()))?;

        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, ws_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot edit tasks".into()));
        }

        let existing_bytes = db::get_document(&mut tx, &task_id.to_string(), &ws_id.to_string())?
            .map(|d| d.automerge_bytes)
            .ok_or_else(|| ServerError::NotFound(task_id.to_string()))?;

        let mut doc = TaskDocument::from_bytes(&existing_bytes)?;
        let now = Utc::now().to_rfc3339();

        if let Some(title) = &input.title {
            doc.set_title(title, &now)?;
        }
        if let Some(desc) = &input.description {
            doc.update_description(desc, &now)?;
        }
        if let Some(sk) = &input.sort_key {
            doc.set_sort_key(sk, &now)?;
        }
        if let Some(due) = &input.due {
            let task_due = nyd_core::TaskDue {
                date: due.date.clone(),
                datetime: due.datetime.clone(),
                timezone: due.timezone.clone(),
                string: due.string.clone(),
                lang: due.lang.clone(),
                is_recurring: due.is_recurring,
            };
            doc.set_due(Some(&task_due), &now)?;
        } else if let Some(due) = &input.due_date {
            if due.trim().is_empty() {
                doc.set_due(None, &now)?;
            } else {
                let existing_due = doc.state()?.due;
                let updated = match existing_due {
                    Some(mut d) => {
                        d.date = due.clone();
                        d
                    }
                    None => nyd_core::TaskDue {
                        date: due.clone(),
                        datetime: None,
                        timezone: None,
                        string: None,
                        lang: None,
                        is_recurring: false,
                    },
                };
                doc.set_due(Some(&updated), &now)?;
            }
        }
        if let Some(dl) = &input.deadline {
            if dl.date.trim().is_empty() {
                doc.set_deadline(None, &now)?;
            } else {
                let deadline = nyd_core::TaskDeadline {
                    date: dl.date.clone(),
                    lang: dl.lang.clone(),
                };
                doc.set_deadline(Some(&deadline), &now)?;
            }
        }
        if input.clear_project {
            doc.set_project_id(None, &now)?;
        } else if let Some(pid_str) = &input.project_id {
            let pid = Uuid::parse_str(pid_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.set_project_id(Some(pid), &now)?;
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
                if let TaskCompletionResult::Rescheduled { completed_copy: copy, .. } = doc.complete_task(Some(actor_id), &now)? {
                    completed_copy = copy.map(|b| *b);
                }
            }
        }
        if let Some(completed) = input.is_completed {
            if completed {
                if !did_complete {
                    if let TaskCompletionResult::Rescheduled { completed_copy: copy, .. } = doc.complete_task(Some(actor_id), &now)? {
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
        if let Some(assignee_str) = &input.assignee_id {
            let uid =
                Uuid::parse_str(assignee_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.set_assignment(Some(uid), Some(actor_id), &now)?;
        }
        for tag_str in &input.add_tags {
            let tid = Uuid::parse_str(tag_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.add_tag(tid, &now)?;
        }
        for tag_str in &input.remove_tags {
            let tid = Uuid::parse_str(tag_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.remove_tag(tid, &now)?;
        }
        for label in &input.add_labels {
            doc.add_label(label, &now)?;
        }
        for label in &input.remove_labels {
            doc.remove_label(label, &now)?;
        }
        for uid_str in &input.add_assignees {
            let uid = Uuid::parse_str(uid_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.add_assignee(uid, &now)?;
        }
        for uid_str in &input.remove_assignees {
            let uid = Uuid::parse_str(uid_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.remove_assignee(uid, &now)?;
        }
        if let Some(ref fids) = input.foreign_sync_ids {
            for (srv, val) in fids {
                doc.set_foreign_sync_id(srv, val, &now)?;
            }
        }
        if let Some((ref srv, ref val)) = input.set_foreign_sync_id {
            doc.set_foreign_sync_id(srv, val, &now)?;
        }
        if let Some(ref srv) = input.remove_foreign_sync_id {
            doc.remove_foreign_sync_id(srv, &now)?;
        }

        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, ws_id, task_id, EntityType::Task, &bytes)?;
        let view = load_server_task_view(&mut tx, task_id)?;

        let mut copy_event: Option<GqlWorkspaceEvent> = None;
        if let Some(mut copy_doc) = completed_copy {
            let copy_id = copy_doc.id()?;
            let copy_bytes = copy_doc.save();
            let copy_seq = persist_and_project_document(&mut tx, ws_id, copy_id, EntityType::Task, &copy_bytes)?;
            copy_event = Some(GqlWorkspaceEvent {
                workspace_id: ws_id.to_string(),
                event_type: "TASK_CREATED".into(),
                entity_id: Some(copy_id.to_string()),
                current_seq: Some(copy_seq),
                timestamp: Utc::now().to_rfc3339(),
            });
        }

        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: ws_id.to_string(),
            event_type: "TASK_UPDATED".into(),
            entity_id: Some(task_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        if let Some(evt) = copy_event {
            self.broadcast_workspace_event(evt);
        }
        Ok(view)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn command_create_task_full(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        project_id: Option<Uuid>,
        parent_task_id: Option<Uuid>,
        assignee_id: Option<Uuid>,
        title: &str,
        description: &str,
        priority: Option<i16>,
    ) -> Result<TaskView, ServerError> {
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, workspace_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot create tasks".into()));
        }

        let last_key = db::get_last_task_sort_key(&mut tx, &workspace_id.to_string())?;
        let sort_key = fractional_index_between(last_key.as_deref(), None)?;
        let task_id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        let mut doc = TaskDocument::new(task_id, workspace_id, title, description, &sort_key, &now)?;
        doc.set_creator_id(Some(actor_id), &now)?;
        if project_id.is_some() {
            doc.set_project_id(project_id, &now)?;
        }
        if parent_task_id.is_some() {
            doc.set_parent_task_id(parent_task_id, &now)?;
        }
        if assignee_id.is_some() {
            doc.set_assignment(assignee_id, Some(actor_id), &now)?;
        }
        if priority.is_some() {
            doc.set_priority(priority, &now)?;
        }

        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, workspace_id, task_id, EntityType::Task, &bytes)?;
        let view = load_server_task_view(&mut tx, task_id)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: workspace_id.to_string(),
            event_type: "TASK_CREATED".into(),
            entity_id: Some(task_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(view)
    }

    pub fn command_set_task_parent(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        task_id: Uuid,
        parent_task_id: Option<Uuid>,
    ) -> Result<TaskView, ServerError> {
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, workspace_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot edit tasks".into()));
        }

        let existing_bytes = db::get_document(&mut tx, &task_id.to_string(), &workspace_id.to_string())?
            .map(|d| d.automerge_bytes)
            .ok_or_else(|| ServerError::NotFound(task_id.to_string()))?;

        let mut doc = TaskDocument::from_bytes(&existing_bytes)?;
        let now = Utc::now().to_rfc3339();
        doc.set_parent_task_id(parent_task_id, &now)?;
        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, workspace_id, task_id, EntityType::Task, &bytes)?;
        let view = load_server_task_view(&mut tx, task_id)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: workspace_id.to_string(),
            event_type: "TASK_UPDATED".into(),
            entity_id: Some(task_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(view)
    }

    pub fn get_users_batch(
        &self,
        actor_id: Uuid,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, UserView>, ServerError> {
        let mut conn = self.conn()?;
        let mut out = HashMap::new();
        let ids_str: Vec<String> = user_ids.iter().map(|u| u.to_string()).collect();
        let rows = db::get_users_batch_for_actor(&mut conn, &actor_id.to_string(), &ids_str)?;
        for u in rows {
            if let Ok(uid) = Uuid::parse_str(&u.id) {
                out.insert(uid, UserView {
                    id: u.id,
                    username: u.username,
                    display_name: u.display_name,
                });
            }
        }
        Ok(out)
    }

    pub fn get_workspaces_batch(
        &self,
        actor_id: Uuid,
        workspace_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, RestWorkspaceView>, ServerError> {
        let mut conn = self.conn()?;
        let mut out = HashMap::new();
        let ids_str: Vec<String> = workspace_ids.iter().map(|u| u.to_string()).collect();
        let rows = db::get_workspaces_batch(&mut conn, &ids_str)?;
        let ws_map: HashMap<String, db::WorkspaceRow> =
            rows.into_iter().map(|w| (w.id.clone(), w)).collect();
        for &wid in workspace_ids {
            let role_opt = db::get_member_role(&mut conn, &wid.to_string(), &actor_id.to_string())?;
            if let Some(role_str) = role_opt {
                if let Some(w) = ws_map.get(&wid.to_string()) {
                    out.insert(wid, RestWorkspaceView {
                        id: wid,
                        name: w.name.clone(),
                        role: Some(WorkspaceRole::parse(&role_str).unwrap_or(WorkspaceRole::Viewer)),
                    });
                }
            }
        }
        Ok(out)
    }

    pub fn get_projects_batch(
        &self,
        actor_id: Uuid,
        project_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProjectView>, ServerError> {
        let mut conn = self.conn()?;
        let mut out = HashMap::new();
        let ids_str: Vec<String> = project_ids.iter().map(|u| u.to_string()).collect();
        let rows = db::get_projects_batch(&mut conn, &ids_str)?;
        for p in rows {
            let role = db::get_member_role(&mut conn, &p.workspace_id, &actor_id.to_string())?;
            if role.is_some() && p.deleted == 0 {
                if let Ok(pid) = Uuid::parse_str(&p.id) {
                    out.insert(
                        pid,
                        ProjectView {
                            id: p.id.clone(),
                            workspace_id: p.workspace_id,
                            raw_parent_id: p.raw_parent_id,
                            effective_parent_id: p.effective_parent_id,
                            has_cycle_conflict: p.has_cycle_conflict != 0,
                            name: p.name,
                            description: p.description,
                            status: p.status,
                            priority: p.priority.map(|v| v as i16),
                            sort_key: p.sort_key,
                            tags: Vec::new(),
                            foreign_sync_ids: serde_json::from_str(&p.foreign_sync_ids_json)
                                .unwrap_or_default(),
                            deleted: false,
                        },
                    );
                }
            }
        }
        Ok(out)
    }

    pub fn get_tasks_batch(
        &self,
        actor_id: Uuid,
        task_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, TaskView>, ServerError> {
        let mut conn = self.conn()?;
        let mut out = HashMap::new();
        for &tid in task_ids {
            if let Some(t) = db::get_task_index(&mut conn, &tid.to_string())? {
                let role = db::get_member_role(&mut conn, &t.workspace_id, &actor_id.to_string())?;
                if role.is_some() && t.deleted == 0 {
                    let view = load_server_task_view(&mut conn, tid)?;
                    out.insert(tid, view);
                }
            }
        }
        Ok(out)
    }

    pub fn get_project_children_batch(
        &self,
        actor_id: Uuid,
        parent_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, Vec<ProjectView>>, ServerError> {
        let mut conn = self.conn()?;
        let mut out: HashMap<Uuid, Vec<ProjectView>> =
            parent_ids.iter().map(|&id| (id, Vec::new())).collect();
        let pids_str: Vec<String> = parent_ids.iter().map(|u| u.to_string()).collect();
        let children = db::list_project_children_batch(&mut conn, &pids_str)?;
        for ch in children {
            let role = db::get_member_role(&mut conn, &ch.workspace_id, &actor_id.to_string())?;
            if role.is_some() {
                if let Some(ref eff) = ch.effective_parent_id {
                    if let Ok(parent_uuid) = Uuid::parse_str(eff) {
                        if let Some(list) = out.get_mut(&parent_uuid) {
                            list.push(ProjectView {
                                id: ch.id.clone(),
                                workspace_id: ch.workspace_id.clone(),
                                raw_parent_id: ch.raw_parent_id.clone(),
                                effective_parent_id: ch.effective_parent_id.clone(),
                                has_cycle_conflict: ch.has_cycle_conflict != 0,
                                name: ch.name.clone(),
                                description: ch.description.clone(),
                                status: ch.status.clone(),
                                priority: ch.priority.map(|v| v as i16),
                                sort_key: ch.sort_key.clone(),
                                tags: Vec::new(),
                                foreign_sync_ids: serde_json::from_str(&ch.foreign_sync_ids_json)
                                    .unwrap_or_default(),
                                deleted: false,
                            });
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn get_project_tasks_batch(
        &self,
        actor_id: Uuid,
        project_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, Vec<TaskView>>, ServerError> {
        let mut conn = self.conn()?;
        let mut out: HashMap<Uuid, Vec<TaskView>> =
            project_ids.iter().map(|&id| (id, Vec::new())).collect();
        let pids_str: Vec<String> = project_ids.iter().map(|u| u.to_string()).collect();
        let tasks = db::list_project_tasks_batch(&mut conn, &pids_str)?;
        for t in tasks {
            let role = db::get_member_role(&mut conn, &t.workspace_id, &actor_id.to_string())?;
            if role.is_some() {
                if let Some(ref pid_str) = t.project_id {
                    if let Ok(pid) = Uuid::parse_str(pid_str) {
                        if let Some(list) = out.get_mut(&pid) {
                            if let Ok(tid) = Uuid::parse_str(&t.id) {
                                if let Ok(view) = load_server_task_view(&mut conn, tid) {
                                    list.push(view);
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn get_subtasks_batch(
        &self,
        actor_id: Uuid,
        parent_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, Vec<TaskView>>, ServerError> {
        let mut conn = self.conn()?;
        let mut out: HashMap<Uuid, Vec<TaskView>> =
            parent_ids.iter().map(|&id| (id, Vec::new())).collect();
        let pids_str: Vec<String> = parent_ids.iter().map(|u| u.to_string()).collect();
        let subtasks = db::list_subtasks_batch(&mut conn, &pids_str)?;
        for t in subtasks {
            let role = db::get_member_role(&mut conn, &t.workspace_id, &actor_id.to_string())?;
            if role.is_some() {
                if let Some(ref pid_str) = t.parent_task_id {
                    if let Ok(pid) = Uuid::parse_str(pid_str) {
                        if let Some(list) = out.get_mut(&pid) {
                            if let Ok(tid) = Uuid::parse_str(&t.id) {
                                if let Ok(view) = load_server_task_view(&mut conn, tid) {
                                    list.push(view);
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn list_tasks(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
    ) -> Result<Vec<TaskView>, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, workspace_id, actor_id)?;
        if !role.can_read() {
            return Err(ServerError::Forbidden("no read access".into()));
        }

        let rows = db::list_tasks(&mut conn, &workspace_id.to_string(), false)?;
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            if let Ok(tid) = Uuid::parse_str(&r.id) {
                if let Ok(v) = load_server_task_view(&mut conn, tid) {
                    out.push(v);
                }
            }
        }
        Ok(out)
    }

    pub fn filter_tasks(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        filter_str: &str,
        tz_offset_minutes: Option<i32>,
    ) -> Result<Vec<TaskView>, ServerError> {
        let trimmed = filter_str.trim();
        if trimmed.is_empty() {
            return self.list_tasks(actor_id, workspace_id);
        }
        let expr = nyd_core::parse_filter(trimmed)
            .map_err(|e| ServerError::BadRequest(format!("invalid filter: {e}")))?;

        let tasks = self.list_tasks(actor_id, workspace_id)?;
        let ctx = self.build_filter_context(actor_id, workspace_id, tz_offset_minutes.unwrap_or(0))?;

        let mut out = Vec::with_capacity(tasks.len());
        for t in tasks {
            let matched = nyd_core::evaluate_filter(&expr, &t, &ctx)
                .map_err(|e| ServerError::BadRequest(format!("invalid filter: {e}")))?;
            if matched {
                out.push(t);
            }
        }
        Ok(out)
    }

    pub fn list_deleted_tasks(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
    ) -> Result<Vec<TaskView>, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, workspace_id, actor_id)?;
        if !role.can_read() {
            return Err(ServerError::Forbidden("no read access".into()));
        }

        let rows = db::list_tasks(&mut conn, &workspace_id.to_string(), true)?;
        let mut out = Vec::new();
        for r in rows {
            if r.deleted != 0 {
                if let Ok(tid) = Uuid::parse_str(&r.id) {
                    if let Ok(v) = load_server_task_view(&mut conn, tid) {
                        out.push(v);
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn list_projects(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
    ) -> Result<Vec<ProjectView>, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, workspace_id, actor_id)?;
        if !role.can_read() {
            return Err(ServerError::Forbidden("no read access".into()));
        }

        let rows = db::list_projects(&mut conn, &workspace_id.to_string(), false)?;
        Ok(rows
            .into_iter()
            .map(|p| ProjectView {
                id: p.id.clone(),
                workspace_id: p.workspace_id,
                raw_parent_id: p.raw_parent_id,
                effective_parent_id: p.effective_parent_id,
                has_cycle_conflict: p.has_cycle_conflict != 0,
                name: p.name,
                description: p.description,
                status: p.status,
                priority: p.priority.map(|v| v as i16),
                sort_key: p.sort_key,
                tags: Vec::new(),
                foreign_sync_ids: serde_json::from_str(&p.foreign_sync_ids_json)
                    .unwrap_or_default(),
                deleted: false,
            })
            .collect())
    }

    pub fn get_task(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        task_id: Uuid,
    ) -> Result<TaskView, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, workspace_id, actor_id)?;
        if !role.can_read() {
            return Err(ServerError::Forbidden("no read access".into()));
        }

        let t = db::get_task_index(&mut conn, &task_id.to_string())?
            .ok_or_else(|| ServerError::NotFound(task_id.to_string()))?;
        if t.workspace_id != workspace_id.to_string() || t.deleted != 0 {
            return Err(ServerError::NotFound(task_id.to_string()));
        }

        load_server_task_view(&mut conn, task_id)
    }

    pub fn get_project(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        project_id: Uuid,
    ) -> Result<ProjectView, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, workspace_id, actor_id)?;
        if !role.can_read() {
            return Err(ServerError::Forbidden("no read access".into()));
        }

        let p = db::get_project_index(&mut conn, &project_id.to_string())?
            .ok_or_else(|| ServerError::NotFound(project_id.to_string()))?;
        if p.workspace_id != workspace_id.to_string() || p.deleted != 0 {
            return Err(ServerError::NotFound(project_id.to_string()));
        }

        load_server_project_view(&mut conn, project_id)
    }

    pub fn command_create_project(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        name: &str,
        description: &str,
        parent_project_id: Option<Uuid>,
    ) -> Result<ProjectView, ServerError> {
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, workspace_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot create projects".into()));
        }

        let last_key = db::get_last_project_sort_key(&mut tx, &workspace_id.to_string())?;
        let sort_key = fractional_index_between(last_key.as_deref(), None)?;
        let project_id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        let mut doc = ProjectDocument::new(
            project_id,
            workspace_id,
            name,
            description,
            parent_project_id,
            &sort_key,
            &now,
        )?;
        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, workspace_id, project_id, EntityType::Project, &bytes)?;
        let view = load_server_project_view(&mut tx, project_id)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: workspace_id.to_string(),
            event_type: "PROJECT_CREATED".into(),
            entity_id: Some(project_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(view)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn command_update_project(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        project_id: Uuid,
        name: Option<&str>,
        description: Option<&str>,
        parent_project_id: Option<Uuid>,
        clear_parent: bool,
        status: Option<&str>,
        priority: Option<i16>,
        sort_key: Option<&str>,
    ) -> Result<ProjectView, ServerError> {
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, workspace_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot edit projects".into()));
        }

        let existing_bytes = db::get_document(&mut tx, &project_id.to_string(), &workspace_id.to_string())?
            .map(|d| d.automerge_bytes)
            .ok_or_else(|| ServerError::NotFound(project_id.to_string()))?;

        let mut doc = ProjectDocument::from_bytes(&existing_bytes)?;
        let now = Utc::now().to_rfc3339();

        if let Some(n) = name {
            doc.set_name(n, &now)?;
        }
        if let Some(desc) = description {
            doc.update_description(desc, &now)?;
        }
        if clear_parent {
            doc.set_parent_project_id(None, &now)?;
        } else if let Some(parent) = parent_project_id {
            doc.set_parent_project_id(Some(parent), &now)?;
        }
        if let Some(st) = status {
            doc.set_status(ProjectStatus::parse(st), &now)?;
        }
        if let Some(p) = priority {
            doc.set_priority(Some(p), &now)?;
        }
        if let Some(sk) = sort_key {
            doc.set_sort_key(sk, &now)?;
        }

        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, workspace_id, project_id, EntityType::Project, &bytes)?;
        let view = load_server_project_view(&mut tx, project_id)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: workspace_id.to_string(),
            event_type: "PROJECT_UPDATED".into(),
            entity_id: Some(project_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(view)
    }

    pub fn command_delete_task(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        task_id: Uuid,
        reason: Option<&str>,
    ) -> Result<bool, ServerError> {
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, workspace_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot delete tasks".into()));
        }

        let existing_bytes = db::get_document(&mut tx, &task_id.to_string(), &workspace_id.to_string())?
            .map(|d| d.automerge_bytes)
            .ok_or_else(|| ServerError::NotFound(task_id.to_string()))?;

        let mut doc = TaskDocument::from_bytes(&existing_bytes)?;
        let now = Utc::now().to_rfc3339();
        doc.delete_task(actor_id, reason, &now)?;
        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, workspace_id, task_id, EntityType::Task, &bytes)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: workspace_id.to_string(),
            event_type: "TASK_DELETED".into(),
            entity_id: Some(task_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(true)
    }

    pub fn command_delete_project(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        project_id: Uuid,
        reason: Option<&str>,
    ) -> Result<bool, ServerError> {
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, workspace_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot delete projects".into()));
        }

        let existing_bytes = db::get_document(&mut tx, &project_id.to_string(), &workspace_id.to_string())?
            .map(|d| d.automerge_bytes)
            .ok_or_else(|| ServerError::NotFound(project_id.to_string()))?;

        let mut doc = ProjectDocument::from_bytes(&existing_bytes)?;
        let now = Utc::now().to_rfc3339();
        doc.delete_project(actor_id, reason, &now)?;
        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, workspace_id, project_id, EntityType::Project, &bytes)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: workspace_id.to_string(),
            event_type: "PROJECT_DELETED".into(),
            entity_id: Some(project_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(true)
    }

    pub fn command_restore_task(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        task_id: Uuid,
    ) -> Result<TaskView, ServerError> {
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, workspace_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot restore tasks".into()));
        }

        let existing_bytes = db::get_document(&mut tx, &task_id.to_string(), &workspace_id.to_string())?
            .map(|d| d.automerge_bytes)
            .ok_or_else(|| ServerError::NotFound(task_id.to_string()))?;

        let mut doc = TaskDocument::from_bytes(&existing_bytes)?;
        let now = Utc::now().to_rfc3339();
        doc.restore_task(&now)?;
        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, workspace_id, task_id, EntityType::Task, &bytes)?;
        let view = load_server_task_view(&mut tx, task_id)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: workspace_id.to_string(),
            event_type: "TASK_RESTORED".into(),
            entity_id: Some(task_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(view)
    }

    // ========================================================================
    // Foreign Sync Lookup
    // ========================================================================

    pub fn find_by_foreign_sync_id(
        &self,
        workspace_id: &str,
        entity_type: &str,
        service: &str,
        foreign_id: &str,
    ) -> Result<Option<String>, ServerError> {
        let mut conn = self.conn()?;
        db::find_entity_by_foreign_id(&mut conn, workspace_id, entity_type, service, foreign_id)
    }

    pub fn command_create_task_input(
        &self,
        actor_id: Uuid,
        input: CreateTaskInput,
    ) -> Result<TaskView, ServerError> {
        let ws_id = Uuid::parse_str(&input.workspace_id)
            .map_err(|e| ServerError::BadRequest(e.to_string()))?;
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, ws_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot create tasks".into()));
        }

        let last_key = db::get_last_task_sort_key(&mut tx, &input.workspace_id)?;
        let sort_key = fractional_index_between(last_key.as_deref(), None)?;
        let task_id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        let mut doc = TaskDocument::new(task_id, ws_id, &input.title, &input.description, &sort_key, &now)?;
        doc.set_creator_id(Some(actor_id), &now)?;
        if let Some(pid_str) = &input.project_id {
            let pid = Uuid::parse_str(pid_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.set_project_id(Some(pid), &now)?;
        }
        if let Some(parent_str) = &input.parent_task_id {
            let pid = Uuid::parse_str(parent_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.set_parent_task_id(Some(pid), &now)?;
        }
        if let Some(prio) = input.priority {
            doc.set_priority(Some(prio), &now)?;
        }
        if let Some(assignee_str) = &input.assignee_id {
            let uid = Uuid::parse_str(assignee_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.set_assignment(Some(uid), Some(actor_id), &now)?;
        }
        if let Some(due) = &input.due {
            let task_due = nyd_core::TaskDue {
                date: due.date.clone(),
                datetime: due.datetime.clone(),
                timezone: due.timezone.clone(),
                string: due.string.clone(),
                lang: due.lang.clone(),
                is_recurring: due.is_recurring,
            };
            doc.set_due(Some(&task_due), &now)?;
        } else if let Some(due) = &input.due_date {
            if !due.trim().is_empty() {
                let task_due = nyd_core::TaskDue {
                    date: due.clone(),
                    datetime: None,
                    timezone: None,
                    string: None,
                    lang: None,
                    is_recurring: false,
                };
                doc.set_due(Some(&task_due), &now)?;
            }
        }
        if let Some(dl) = &input.deadline {
            if !dl.date.trim().is_empty() {
                let deadline = nyd_core::TaskDeadline {
                    date: dl.date.clone(),
                    lang: dl.lang.clone(),
                };
                doc.set_deadline(Some(&deadline), &now)?;
            }
        }
        if let Some(dur) = &input.duration {
            let unit = match dur.unit.to_lowercase().as_str() {
                "day" | "days" | "d" => nyd_core::DurationUnit::Day,
                _ => nyd_core::DurationUnit::Minute,
            };
            let duration = nyd_core::TaskDuration {
                amount: dur.amount,
                unit,
            };
            doc.set_duration(Some(&duration), &now)?;
        }
        for label in &input.labels {
            doc.add_label(label, &now)?;
        }
        for (srv, val) in &input.foreign_sync_ids {
            doc.set_foreign_sync_id(srv, val, &now)?;
        }
        if let Some(url) = &input.url {
            doc.set_url(Some(url), &now)?;
        }

        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, ws_id, task_id, EntityType::Task, &bytes)?;
        let view = load_server_task_view(&mut tx, task_id)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: ws_id.to_string(),
            event_type: "TASK_CREATED".into(),
            entity_id: Some(task_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(view)
    }

    pub fn command_create_project_input(
        &self,
        actor_id: Uuid,
        input: CreateProjectInput,
    ) -> Result<ProjectView, ServerError> {
        let ws_id = Uuid::parse_str(&input.workspace_id)
            .map_err(|e| ServerError::BadRequest(e.to_string()))?;
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, ws_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot create projects".into()));
        }

        let parent_id = match input.parent_project_id {
            Some(ref p) => Some(Uuid::parse_str(p).map_err(|e| ServerError::BadRequest(e.to_string()))?),
            None => None,
        };

        let last_key = db::get_last_project_sort_key(&mut tx, &input.workspace_id)?;
        let sort_key = fractional_index_between(last_key.as_deref(), None)?;
        let project_id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        let mut doc = ProjectDocument::new(
            project_id,
            ws_id,
            &input.name,
            &input.description,
            parent_id,
            &sort_key,
            &now,
        )?;
        for (srv, val) in &input.foreign_sync_ids {
            doc.set_foreign_sync_id(srv, val, &now)?;
        }

        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, ws_id, project_id, EntityType::Project, &bytes)?;
        let view = load_server_project_view(&mut tx, project_id)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: ws_id.to_string(),
            event_type: "PROJECT_CREATED".into(),
            entity_id: Some(project_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(view)
    }

    pub fn command_update_project_input(
        &self,
        actor_id: Uuid,
        input: UpdateProjectInput,
    ) -> Result<ProjectView, ServerError> {
        let ws_id = Uuid::parse_str(&input.workspace_id)
            .map_err(|e| ServerError::BadRequest(e.to_string()))?;
        let project_id = Uuid::parse_str(&input.project_id)
            .map_err(|e| ServerError::BadRequest(e.to_string()))?;

        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, ws_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot edit projects".into()));
        }

        let existing_bytes = db::get_document(&mut tx, &project_id.to_string(), &ws_id.to_string())?
            .map(|d| d.automerge_bytes)
            .ok_or_else(|| ServerError::NotFound(project_id.to_string()))?;

        let mut doc = ProjectDocument::from_bytes(&existing_bytes)?;
        let now = Utc::now().to_rfc3339();

        if let Some(n) = &input.name {
            doc.set_name(n, &now)?;
        }
        if let Some(desc) = &input.description {
            doc.update_description(desc, &now)?;
        }
        if input.clear_parent_project {
            doc.set_parent_project_id(None, &now)?;
        } else if let Some(ref parent_str) = input.parent_project_id {
            let pid = Uuid::parse_str(parent_str).map_err(|e| ServerError::BadRequest(e.to_string()))?;
            doc.set_parent_project_id(Some(pid), &now)?;
        }
        if let Some(ref st) = input.status {
            doc.set_status(ProjectStatus::parse(st), &now)?;
        }
        if let Some(p) = input.priority {
            doc.set_priority(Some(p), &now)?;
        }
        if let Some(ref sk) = input.sort_key {
            doc.set_sort_key(sk, &now)?;
        }
        if let Some(ref fids) = input.foreign_sync_ids {
            for (srv, val) in fids {
                doc.set_foreign_sync_id(srv, val, &now)?;
            }
        }
        if let Some((ref srv, ref val)) = input.set_foreign_sync_id {
            doc.set_foreign_sync_id(srv, val, &now)?;
        }
        if let Some(ref srv) = input.remove_foreign_sync_id {
            doc.remove_foreign_sync_id(srv, &now)?;
        }

        let bytes = doc.save();
        let seq = persist_and_project_document(&mut tx, ws_id, project_id, EntityType::Project, &bytes)?;
        let view = load_server_project_view(&mut tx, project_id)?;
        tx.commit()?;

        self.broadcast_workspace_event(GqlWorkspaceEvent {
            workspace_id: ws_id.to_string(),
            event_type: "PROJECT_UPDATED".into(),
            entity_id: Some(project_id.to_string()),
            current_seq: Some(seq),
            timestamp: Utc::now().to_rfc3339(),
        });
        Ok(view)
    }
}

pub struct ServerWorkspaceStore<'a> {
    pub store: &'a ServerStore,
    pub actor_id: Uuid,
    pub workspace_id: Uuid,
}

impl<'a> nyd_core::dto::SyncEntityStore for ServerWorkspaceStore<'a> {
    fn find_by_foreign_id(
        &self,
        workspace_id: &str,
        entity_type: &str,
        service: &str,
        foreign_id: &str,
    ) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
        self.store
            .find_by_foreign_sync_id(workspace_id, entity_type, service, foreign_id)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
    }

    fn create_project(
        &self,
        input: CreateProjectInput,
    ) -> Result<ProjectView, Box<dyn std::error::Error + Send + Sync>> {
        self.store
            .command_create_project_input(self.actor_id, input)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
    }

    fn update_project(
        &self,
        input: UpdateProjectInput,
    ) -> Result<ProjectView, Box<dyn std::error::Error + Send + Sync>> {
        self.store
            .command_update_project_input(self.actor_id, input)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
    }

    fn create_task(
        &self,
        input: CreateTaskInput,
    ) -> Result<TaskView, Box<dyn std::error::Error + Send + Sync>> {
        self.store
            .command_create_task_input(self.actor_id, input)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
    }

    fn update_task(
        &self,
        input: UpdateTaskInput,
    ) -> Result<TaskView, Box<dyn std::error::Error + Send + Sync>> {
        self.store
            .command_update_task(self.actor_id, input)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
    }

    fn list_projects(
        &self,
        workspace_id: &str,
    ) -> Result<Vec<ProjectView>, Box<dyn std::error::Error + Send + Sync>> {
        let ws_uuid = Uuid::parse_str(workspace_id)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        self.store
            .list_projects(self.actor_id, ws_uuid)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
    }

    fn query_tasks(
        &self,
        workspace_id: &str,
        project_id: Option<&str>,
        include_completed: bool,
    ) -> Result<Vec<TaskView>, Box<dyn std::error::Error + Send + Sync>> {
        let ws_uuid = Uuid::parse_str(workspace_id)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        let mut tasks = self
            .store
            .list_tasks(self.actor_id, ws_uuid)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        if let Some(pid) = project_id {
            tasks.retain(|t| t.project_id.as_deref() == Some(pid));
        }
        if !include_completed {
            tasks.retain(|t| !t.is_completed && !t.deleted);
        }
        Ok(tasks)
    }

    fn upsert_label(
        &self,
        workspace_id: &str,
        name: &str,
        color: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let ws_uuid = Uuid::parse_str(workspace_id)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        self.store
            .create_workspace_label(self.actor_id, ws_uuid, name, color)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        Ok(())
    }

    fn upsert_saved_filter(
        &self,
        workspace_id: &str,
        name: &str,
        query: &str,
        color: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let ws_uuid = Uuid::parse_str(workspace_id)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        let existing = self
            .store
            .list_workspace_filters(self.actor_id, ws_uuid, None)
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        if let Some(found) = existing.into_iter().find(|f| f.name.eq_ignore_ascii_case(name)) {
            let filter_uuid = Uuid::parse_str(&found.id)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
            self.store
                .update_workspace_filter(
                    self.actor_id,
                    ws_uuid,
                    filter_uuid,
                    Some(name),
                    Some(query),
                    color,
                )
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        } else {
            self.store
                .create_workspace_filter(self.actor_id, ws_uuid, name, query, color)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        }
        Ok(())
    }
}
