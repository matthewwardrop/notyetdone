use std::collections::HashMap;
use uuid::Uuid;

use crate::db::{self, DbConn, TxGuard};
use crate::{
    GqlLabel, GqlSavedFilter, RestWorkspaceView,
    ServerError, WorkspaceMemberDetailView, WorkspaceMemberRecord, WorkspaceRole,
};

use super::auth::is_admin_tx;
use super::ServerStore;

impl ServerStore {
    pub fn list_workspace_labels(&self, ws_id: Uuid) -> Result<Vec<GqlLabel>, ServerError> {
        let mut conn = self.conn()?;
        let rows = db::list_workspace_labels(&mut conn, &ws_id.to_string())?;
        Ok(rows
            .into_iter()
            .map(|r| GqlLabel {
                name: r.name,
                color: r.color,
            })
            .collect())
    }

    pub fn create_workspace_label(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        name: &str,
        color: Option<&str>,
    ) -> Result<GqlLabel, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, ws_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot create labels".into()));
        }
        db::upsert_workspace_label(&mut conn, &ws_id.to_string(), name, color)?;
        Ok(GqlLabel {
            name: name.to_string(),
            color: color.map(|s| s.to_string()),
        })
    }

    pub fn delete_workspace_label(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        name: &str,
    ) -> Result<bool, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, ws_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot delete labels".into()));
        }
        db::delete_workspace_label(&mut conn, &ws_id.to_string(), name)
    }

    pub fn list_workspace_filters(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        tz_offset_minutes: Option<i32>,
    ) -> Result<Vec<GqlSavedFilter>, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, ws_id, actor_id)?;
        if !role.can_read() {
            return Err(ServerError::Forbidden("no read access".into()));
        }
        let rows = db::list_workspace_filters(&mut conn, &ws_id.to_string())?;
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        drop(conn);

        let queries: Vec<String> = rows.iter().map(|r| r.query.clone()).collect();
        let counts = self.count_filter_queries(actor_id, ws_id, &queries, tz_offset_minutes)?;

        Ok(rows
            .into_iter()
            .zip(counts)
            .map(|(r, task_count)| GqlSavedFilter {
                id: r.id,
                workspace_id: r.workspace_id,
                name: r.name,
                query: r.query,
                color: r.color,
                sort_key: r.sort_key,
                task_count,
                created_at: r.created_at,
                updated_at: r.updated_at,
            })
            .collect())
    }

    pub(crate) fn build_filter_context(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        tz_offset_minutes: i32,
    ) -> Result<nyd_core::FilterContext, ServerError> {
        let projects = self.list_projects(actor_id, ws_id)?;
        let members = self
            .list_workspace_members_detail(actor_id, ws_id)
            .unwrap_or_default();
        let mut user_entries = Vec::with_capacity(members.len() * 2);
        for m in members {
            user_entries.push((m.user_id.clone(), m.username));
            user_entries.push((m.user_id, m.display_name));
        }
        Ok(nyd_core::FilterContext::new(&projects, chrono::Utc::now())
            .with_users(user_entries)
            .with_tz_offset(tz_offset_minutes))
    }

    pub fn count_filter_queries(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        queries: &[String],
        tz_offset_minutes: Option<i32>,
    ) -> Result<Vec<i64>, ServerError> {
        if queries.is_empty() {
            return Ok(Vec::new());
        }
        let open_tasks: Vec<nyd_core::TaskView> = self
            .list_tasks(actor_id, ws_id)?
            .into_iter()
            .filter(|t| !t.is_completed && !t.deleted)
            .collect();
        let ctx = self.build_filter_context(actor_id, ws_id, tz_offset_minutes.unwrap_or(0))?;

        Ok(queries
            .iter()
            .map(|q| match nyd_core::parse_filter(q) {
                Ok(expr) => open_tasks
                    .iter()
                    .filter(|t| nyd_core::evaluate_filter(&expr, t, &ctx).unwrap_or(false))
                    .count() as i64,
                Err(_) => 0,
            })
            .collect())
    }

    fn count_matching_open_tasks(&self, actor_id: Uuid, ws_id: Uuid, query: &str) -> i64 {
        self.count_filter_queries(actor_id, ws_id, &[query.to_string()], None)
            .ok()
            .and_then(|v| v.into_iter().next())
            .unwrap_or(0)
    }

    pub fn create_workspace_filter(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        name: &str,
        query: &str,
        color: Option<&str>,
        sort_key: Option<&str>,
    ) -> Result<GqlSavedFilter, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, ws_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot create filters".into()));
        }
        let clean_name = name.trim();
        if clean_name.is_empty() {
            return Err(ServerError::BadRequest("filter name cannot be empty".into()));
        }
        let clean_query = query.trim();
        nyd_core::parse_filter(clean_query)
            .map_err(|e| ServerError::BadRequest(format!("invalid filter query: {e}")))?;

        let next_sort_key = match sort_key.map(str::trim).filter(|s| !s.is_empty()) {
            Some(sk) => sk.to_string(),
            None => {
                let last_key = db::get_last_filter_sort_key(&mut conn, &ws_id.to_string())?;
                nyd_core::fractional_index_between(last_key.as_deref(), None)?
            }
        };

        let now = chrono::Utc::now().to_rfc3339();
        let row = db::WorkspaceFilterRow {
            id: Uuid::new_v4().to_string(),
            workspace_id: ws_id.to_string(),
            name: clean_name.to_string(),
            query: clean_query.to_string(),
            color: color.map(|s| s.to_string()),
            sort_key: next_sort_key,
            created_at: now.clone(),
            updated_at: now,
        };
        db::insert_workspace_filter(&mut conn, &row)?;
        drop(conn);
        let task_count = self.count_matching_open_tasks(actor_id, ws_id, &row.query);
        Ok(GqlSavedFilter {
            id: row.id,
            workspace_id: row.workspace_id,
            name: row.name,
            query: row.query,
            color: row.color,
            sort_key: row.sort_key,
            task_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }

    pub fn update_workspace_filter(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        filter_id: Uuid,
        name: Option<&str>,
        query: Option<&str>,
        color: Option<&str>,
        sort_key: Option<&str>,
    ) -> Result<GqlSavedFilter, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, ws_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot update filters".into()));
        }
        let existing = db::get_workspace_filter(&mut conn, &ws_id.to_string(), &filter_id.to_string())?
            .ok_or_else(|| ServerError::NotFound("saved filter not found".into()))?;

        let next_name = name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&existing.name)
            .to_string();
        let next_query = match query {
            Some(q) => {
                let clean = q.trim();
                nyd_core::parse_filter(clean)
                    .map_err(|e| ServerError::BadRequest(format!("invalid filter query: {e}")))?;
                clean.to_string()
            }
            None => existing.query,
        };
        let next_color = color.map(|s| s.to_string()).or(existing.color);
        let next_sort_key = sort_key
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or(existing.sort_key);
        let now = chrono::Utc::now().to_rfc3339();

        db::update_workspace_filter_row(
            &mut conn,
            &ws_id.to_string(),
            &filter_id.to_string(),
            &next_name,
            &next_query,
            next_color.as_deref(),
            &next_sort_key,
            &now,
        )?;
        drop(conn);
        let task_count = self.count_matching_open_tasks(actor_id, ws_id, &next_query);

        Ok(GqlSavedFilter {
            id: existing.id,
            workspace_id: existing.workspace_id,
            name: next_name,
            query: next_query,
            color: next_color,
            sort_key: next_sort_key,
            task_count,
            created_at: existing.created_at,
            updated_at: now,
        })
    }

    pub fn delete_workspace_filter(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        filter_id: Uuid,
    ) -> Result<bool, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, ws_id, actor_id)?;
        if !role.can_edit() {
            return Err(ServerError::Forbidden("viewer cannot delete filters".into()));
        }
        db::delete_workspace_filter_row(&mut conn, &ws_id.to_string(), &filter_id.to_string())
    }

    pub fn list_workspaces(&self, user_id: Uuid) -> Result<Vec<RestWorkspaceView>, ServerError> {
        let mut conn = self.conn()?;
        let rows = db::list_workspaces_for_user(&mut conn, &user_id.to_string())?;
        Ok(rows
            .into_iter()
            .map(|(w, role_str)| RestWorkspaceView {
                id: Uuid::parse_str(&w.id).unwrap_or_default(),
                name: w.name,
                role: Some(WorkspaceRole::parse(&role_str).unwrap_or(WorkspaceRole::Viewer)),
            })
            .collect())
    }

    pub fn get_workspace(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
    ) -> Result<RestWorkspaceView, ServerError> {
        let mut conn = self.conn()?;
        let role_str = db::get_member_role(&mut conn, &ws_id.to_string(), &actor_id.to_string())?
            .ok_or_else(|| ServerError::Forbidden("no access to workspace".into()))?;
        let ws = db::get_workspace(&mut conn, &ws_id.to_string())?
            .ok_or_else(|| ServerError::NotFound(ws_id.to_string()))?;
        Ok(RestWorkspaceView {
            id: Uuid::parse_str(&ws.id).unwrap_or_default(),
            name: ws.name,
            role: Some(WorkspaceRole::parse(&role_str).unwrap_or(WorkspaceRole::Viewer)),
        })
    }

    pub fn create_workspace(&self, owner_id: Uuid, name: &str) -> Result<Uuid, ServerError> {
        let ws_id = Uuid::new_v4();
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        db::insert_workspace(&mut tx, &db::WorkspaceRow {
            id: ws_id.to_string(),
            name: name.to_string(),
            current_seq: 0,
        })?;
        db::set_member_role(
            &mut tx,
            &ws_id.to_string(),
            &owner_id.to_string(),
            WorkspaceRole::Owner.as_str(),
        )?;
        tx.commit()?;
        Ok(ws_id)
    }

    pub fn set_member_role(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        target_user: Uuid,
        role: WorkspaceRole,
    ) -> Result<(), ServerError> {
        let mut conn = self.conn()?;
        if !can_actor_manage_workspace_members_tx(&mut conn, ws_id, actor_id) {
            return Err(ServerError::Forbidden(
                "actor cannot manage workspace members".into(),
            ));
        }
        db::set_member_role(&mut conn, &ws_id.to_string(), &target_user.to_string(), role.as_str())?;
        Ok(())
    }

    pub fn check_role(
        &self,
        workspace_id: Uuid,
        actor_id: Uuid,
    ) -> Result<WorkspaceRole, ServerError> {
        let mut conn = self.conn()?;
        get_member_role_tx(&mut conn, workspace_id, actor_id)
    }

    pub fn list_workspace_members_detail(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
    ) -> Result<Vec<WorkspaceMemberDetailView>, ServerError> {
        let mut conn = self.conn()?;
        let actor_role = get_member_role_tx(&mut conn, ws_id, actor_id)?;
        if !actor_role.can_read() {
            return Err(ServerError::Forbidden("no access to workspace".into()));
        }
        let rows = db::list_members_with_users(&mut conn, &ws_id.to_string())?;
        Ok(rows
            .into_iter()
            .map(|(m, u)| WorkspaceMemberDetailView {
                ok: true,
                user_id: u.id,
                username: u.username,
                display_name: u.display_name,
                email: u.email,
                role: WorkspaceRole::parse(&m.role).unwrap_or(WorkspaceRole::Viewer),
            })
            .collect())
    }

    pub fn invite_workspace_member(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        username_or_email: &str,
        role: WorkspaceRole,
    ) -> Result<WorkspaceMemberDetailView, ServerError> {
        let clean = username_or_email.trim();
        let mut conn = self.conn()?;
        if !can_actor_manage_workspace_members_tx(&mut conn, ws_id, actor_id) {
            return Err(ServerError::Forbidden(
                "Only workspace owners and administrators can invite or add members".into(),
            ));
        }

        let target_user = db::get_user_by_id(&mut conn, clean)?
            .or_else(|| db::get_user_by_username(&mut conn, clean).ok().flatten())
            .or_else(|| db::get_user_by_email(&mut conn, clean).ok().flatten())
            .ok_or_else(|| {
                ServerError::NotFound(format!(
                    "No user found matching '{clean}'. Please ensure they have registered an account first."
                ))
            })?;

        if target_user.is_active == 0 {
            return Err(ServerError::BadRequest(
                "cannot add deactivated user to workspace".into(),
            ));
        }

        db::set_member_role(&mut conn, &ws_id.to_string(), &target_user.id, role.as_str())?;

        Ok(WorkspaceMemberDetailView {
            ok: true,
            user_id: target_user.id,
            username: target_user.username,
            display_name: target_user.display_name,
            email: target_user.email,
            role,
        })
    }

    pub fn update_workspace_member_role_detail(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        target_user_id: Uuid,
        new_role: WorkspaceRole,
    ) -> Result<WorkspaceMemberDetailView, ServerError> {
        let mut conn = self.conn()?;
        if !can_actor_manage_workspace_members_tx(&mut conn, ws_id, actor_id) {
            return Err(ServerError::Forbidden(
                "Only workspace owners and administrators can change roles".into(),
            ));
        }

        let target_user = db::get_user_by_id(&mut conn, &target_user_id.to_string())?
            .ok_or_else(|| {
                ServerError::NotFound(format!(
                    "User {target_user_id} is not a member of this workspace"
                ))
            })?;

        let current_role_str = db::get_member_role(&mut conn, &ws_id.to_string(), &target_user_id.to_string())?
            .ok_or_else(|| {
                ServerError::NotFound(format!(
                    "User {target_user_id} is not a member of this workspace"
                ))
            })?;

        let is_sys_admin = is_admin_tx(&mut conn, actor_id);
        let actor_role = get_member_role_tx(&mut conn, ws_id, actor_id).ok();

        if !is_sys_admin
            && actor_role != Some(WorkspaceRole::Owner)
            && current_role_str == WorkspaceRole::Owner.as_str()
        {
            return Err(ServerError::Forbidden(
                "Only workspace owners can modify owner roles".into(),
            ));
        }
        if !is_sys_admin
            && actor_role != Some(WorkspaceRole::Owner)
            && new_role == WorkspaceRole::Owner
        {
            return Err(ServerError::Forbidden(
                "Only workspace owners can promote members to owner".into(),
            ));
        }

        if current_role_str == WorkspaceRole::Owner.as_str() && new_role != WorkspaceRole::Owner {
            let owner_count = db::count_workspace_owners(&mut conn, &ws_id.to_string()).unwrap_or(0);
            if owner_count <= 1 {
                return Err(ServerError::BadRequest(
                    "Cannot demote the sole owner of the workspace. Promote another member first.".into(),
                ));
            }
        }

        db::set_member_role(
            &mut conn,
            &ws_id.to_string(),
            &target_user_id.to_string(),
            new_role.as_str(),
        )?;

        Ok(WorkspaceMemberDetailView {
            ok: true,
            user_id: target_user.id,
            username: target_user.username,
            display_name: target_user.display_name,
            email: target_user.email,
            role: new_role,
        })
    }

    pub fn remove_workspace_member_detail(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        target_user_id: Uuid,
    ) -> Result<bool, ServerError> {
        let mut conn = self.conn()?;
        let is_self = actor_id == target_user_id;
        if !is_self && !can_actor_manage_workspace_members_tx(&mut conn, ws_id, actor_id) {
            return Err(ServerError::Forbidden(
                "Only workspace owners and administrators can remove members".into(),
            ));
        }

        let current_role_str = db::get_member_role(&mut conn, &ws_id.to_string(), &target_user_id.to_string())?
            .ok_or_else(|| {
                ServerError::NotFound(format!(
                    "User {target_user_id} is not a member of this workspace"
                ))
            })?;

        let is_sys_admin = is_admin_tx(&mut conn, actor_id);
        let actor_role = get_member_role_tx(&mut conn, ws_id, actor_id).ok();

        if !is_self
            && !is_sys_admin
            && actor_role != Some(WorkspaceRole::Owner)
            && current_role_str == WorkspaceRole::Owner.as_str()
        {
            return Err(ServerError::Forbidden(
                "Only workspace owners can remove an owner".into(),
            ));
        }

        if current_role_str == WorkspaceRole::Owner.as_str() {
            let owner_count = db::count_workspace_owners(&mut conn, &ws_id.to_string()).unwrap_or(0);
            if owner_count <= 1 {
                return Err(ServerError::BadRequest(
                    "Cannot remove the sole owner of the workspace. Transfer ownership or delete the workspace.".into(),
                ));
            }
        }

        db::remove_member(&mut conn, &ws_id.to_string(), &target_user_id.to_string())?;
        Ok(true)
    }

    pub fn add_workspace_user(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        target_user: Uuid,
        role: WorkspaceRole,
    ) -> Result<WorkspaceMemberRecord, ServerError> {
        let mem = self.invite_workspace_member(actor_id, ws_id, &target_user.to_string(), role)?;
        Ok(WorkspaceMemberRecord {
            workspace_id: ws_id,
            user_id: Uuid::parse_str(&mem.user_id).unwrap_or(target_user),
            role: mem.role,
        })
    }

    pub fn update_workspace_user_role(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        target_user: Uuid,
        role: WorkspaceRole,
    ) -> Result<WorkspaceMemberRecord, ServerError> {
        self.set_member_role(actor_id, ws_id, target_user, role)?;
        Ok(WorkspaceMemberRecord {
            workspace_id: ws_id,
            user_id: target_user,
            role,
        })
    }

    pub fn remove_workspace_user(
        &self,
        actor_id: Uuid,
        ws_id: Uuid,
        target_user: Uuid,
    ) -> Result<bool, ServerError> {
        self.remove_workspace_member_detail(actor_id, ws_id, target_user)?;
        Ok(true)
    }

    pub fn get_workspace_members_batch(
        &self,
        actor_id: Uuid,
        workspace_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, Vec<WorkspaceMemberRecord>>, ServerError> {
        let mut conn = self.conn()?;
        let mut out: HashMap<Uuid, Vec<WorkspaceMemberRecord>> =
            workspace_ids.iter().map(|&id| (id, Vec::new())).collect();

        for &ws_id in workspace_ids {
            let actor_role = db::get_member_role(&mut conn, &ws_id.to_string(), &actor_id.to_string())?;
            if actor_role.is_some() {
                let rows = db::list_members_by_workspace(&mut conn, &ws_id.to_string())?;
                let members = rows
                    .into_iter()
                    .map(|r| WorkspaceMemberRecord {
                        workspace_id: ws_id,
                        user_id: Uuid::parse_str(&r.user_id).unwrap(),
                        role: WorkspaceRole::parse(&r.role).unwrap_or(WorkspaceRole::Viewer),
                    })
                    .collect();
                out.insert(ws_id, members);
            }
        }
        Ok(out)
    }

}

pub fn get_member_role_tx(
    conn: &mut DbConn,
    workspace_id: Uuid,
    user_id: Uuid,
) -> Result<WorkspaceRole, ServerError> {
    let role_str = db::get_member_role(conn, &workspace_id.to_string(), &user_id.to_string())?
        .ok_or_else(|| ServerError::Forbidden(format!(
            "user {user_id} is not a member of workspace {workspace_id}"
        )))?;
    WorkspaceRole::parse(&role_str)
}

pub fn can_actor_manage_workspace_members_tx(
    conn: &mut DbConn,
    workspace_id: Uuid,
    actor_id: Uuid,
) -> bool {
    if is_admin_tx(conn, actor_id) {
        return true;
    }
    match get_member_role_tx(conn, workspace_id, actor_id) {
        Ok(role) => role.can_manage_members(),
        Err(_) => false,
    }
}

