use diesel::prelude::*;
use crate::db::connection::{lower, DbConn};
use crate::db::models::*;
use crate::db::schema::*;
use crate::with_conn;
use crate::ServerError;

// ============================================================================
// Server Config
// ============================================================================

pub fn get_config(conn: &mut DbConn, cfg_key: &str) -> Result<Option<String>, ServerError> {
    with_conn!(conn, c => {
        server_config::table
            .filter(server_config::key.eq(cfg_key))
            .select(server_config::value)
            .first::<String>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn set_config(conn: &mut DbConn, cfg_key: &str, cfg_val: &str) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(server_config::table)
            .values((
                server_config::key.eq(cfg_key),
                server_config::value.eq(cfg_val),
            ))
            .on_conflict(server_config::key)
            .do_update()
            .set(server_config::value.eq(cfg_val))
            .execute(c)?;
        Ok(())
    })
}

// ============================================================================
// Users
// ============================================================================

pub fn count_users(conn: &mut DbConn) -> Result<i64, ServerError> {
    with_conn!(conn, c => {
        users::table.count().get_result(c).map_err(Into::into)
    })
}

pub fn count_other_active_admins(conn: &mut DbConn, exclude_user_id: &str) -> Result<i64, ServerError> {
    with_conn!(conn, c => {
        users::table
            .filter(users::is_admin.eq(1))
            .filter(users::is_active.eq(1))
            .filter(users::id.ne(exclude_user_id))
            .count()
            .get_result(c)
            .map_err(Into::into)
    })
}

pub fn get_user_by_id(conn: &mut DbConn, user_id: &str) -> Result<Option<UserRow>, ServerError> {
    with_conn!(conn, c => {
        users::table
            .filter(users::id.eq(user_id))
            .first::<UserRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn get_user_by_username(conn: &mut DbConn, uname: &str) -> Result<Option<UserRow>, ServerError> {
    let lower_uname = uname.trim().to_lowercase();
    with_conn!(conn, c => {
        users::table
            .filter(lower(users::username).eq(lower_uname))
            .first::<UserRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn get_user_by_email(conn: &mut DbConn, email_addr: &str) -> Result<Option<UserRow>, ServerError> {
    let lower_email = email_addr.trim().to_lowercase();
    with_conn!(conn, c => {
        users::table
            .filter(users::email.is_not_null())
            .filter(lower(users::email.assume_not_null()).eq(lower_email))
            .first::<UserRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn list_all_users(conn: &mut DbConn) -> Result<Vec<UserRow>, ServerError> {
    with_conn!(conn, c => {
        users::table
            .order_by((users::is_admin.desc(), users::created_at.asc()))
            .load::<UserRow>(c)
            .map_err(Into::into)
    })
}

pub fn get_users_batch(conn: &mut DbConn, user_ids: &[String]) -> Result<Vec<UserRow>, ServerError> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    with_conn!(conn, c => {
        users::table
            .filter(users::id.eq_any(user_ids))
            .load::<UserRow>(c)
            .map_err(Into::into)
    })
}

pub fn get_users_batch_for_actor(
    conn: &mut DbConn,
    actor_id: &str,
    user_ids: &[String],
) -> Result<Vec<UserRow>, ServerError> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    with_conn!(conn, c => {
        let actor_workspaces = workspace_members::table
            .filter(workspace_members::user_id.eq(actor_id))
            .select(workspace_members::workspace_id)
            .load::<String>(c)?;

        let mut allowed: std::collections::HashSet<String> = std::collections::HashSet::new();
        if user_ids.contains(&actor_id.to_string()) {
            allowed.insert(actor_id.to_string());
        }
        if !actor_workspaces.is_empty() {
            let shared = workspace_members::table
                .filter(workspace_members::workspace_id.eq_any(&actor_workspaces))
                .filter(workspace_members::user_id.eq_any(user_ids))
                .select(workspace_members::user_id)
                .load::<String>(c)?;
            allowed.extend(shared);
        }

        if allowed.is_empty() {
            return Ok(Vec::new());
        }

        let allowed_vec: Vec<String> = allowed.into_iter().collect();
        users::table
            .filter(users::id.eq_any(&allowed_vec))
            .load::<UserRow>(c)
            .map_err(Into::into)
    })
}

pub fn insert_user(conn: &mut DbConn, user: &UserRow) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(users::table)
            .values(user)
            .execute(c)?;
        Ok(())
    })
}

pub fn update_user_fields(
    conn: &mut DbConn,
    user_id: &str,
    display_name: Option<&str>,
    email: Option<Option<&str>>,
    is_admin: Option<bool>,
    is_active: Option<bool>,
) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        if let Some(dname) = display_name {
            diesel::update(users::table.filter(users::id.eq(user_id)))
                .set(users::display_name.eq(dname))
                .execute(c)?;
        }
        if let Some(em) = email {
            diesel::update(users::table.filter(users::id.eq(user_id)))
                .set(users::email.eq(em))
                .execute(c)?;
        }
        if let Some(adm) = is_admin {
            diesel::update(users::table.filter(users::id.eq(user_id)))
                .set(users::is_admin.eq(if adm { 1 } else { 0 }))
                .execute(c)?;
        }
        if let Some(act) = is_active {
            diesel::update(users::table.filter(users::id.eq(user_id)))
                .set(users::is_active.eq(if act { 1 } else { 0 }))
                .execute(c)?;
        }
        Ok(())
    })
}

pub fn set_user_password(
    conn: &mut DbConn,
    user_id: &str,
    password_hash: Option<&str>,
) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::update(users::table.filter(users::id.eq(user_id)))
            .set(users::password_hash.eq(password_hash))
            .execute(c)?;
        Ok(())
    })
}

pub fn delete_user(conn: &mut DbConn, user_id: &str) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::delete(users::table.filter(users::id.eq(user_id))).execute(c)?;
        Ok(())
    })
}

// ============================================================================
// API Tokens
// ============================================================================

pub fn insert_api_token(conn: &mut DbConn, token: &ApiTokenRow) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(api_tokens::table)
            .values(token)
            .execute(c)?;
        Ok(())
    })
}

pub fn authenticate_token_hash(conn: &mut DbConn, thash: &str) -> Result<Option<(String, i32)>, ServerError> {
    with_conn!(conn, c => {
        api_tokens::table
            .inner_join(users::table)
            .filter(api_tokens::token_hash.eq(thash))
            .filter(api_tokens::revoked_at.is_null())
            .select((users::id, users::is_active))
            .first::<(String, i32)>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn list_api_tokens(conn: &mut DbConn, user_id: &str) -> Result<Vec<ApiTokenRow>, ServerError> {
    with_conn!(conn, c => {
        api_tokens::table
            .filter(api_tokens::user_id.eq(user_id))
            .order_by(api_tokens::created_at.desc())
            .load::<ApiTokenRow>(c)
            .map_err(Into::into)
    })
}

pub fn count_active_tokens_for_user(conn: &mut DbConn, user_id: &str) -> Result<i64, ServerError> {
    with_conn!(conn, c => {
        api_tokens::table
            .filter(api_tokens::user_id.eq(user_id))
            .filter(api_tokens::revoked_at.is_null())
            .count()
            .get_result(c)
            .map_err(Into::into)
    })
}

// ============================================================================
// Workspaces & Members
// ============================================================================

pub fn get_workspace(conn: &mut DbConn, ws_id: &str) -> Result<Option<WorkspaceRow>, ServerError> {
    with_conn!(conn, c => {
        workspaces::table
            .filter(workspaces::id.eq(ws_id))
            .first::<WorkspaceRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn get_workspaces_batch(conn: &mut DbConn, ws_ids: &[String]) -> Result<Vec<WorkspaceRow>, ServerError> {
    if ws_ids.is_empty() {
        return Ok(Vec::new());
    }
    with_conn!(conn, c => {
        workspaces::table
            .filter(workspaces::id.eq_any(ws_ids))
            .load::<WorkspaceRow>(c)
            .map_err(Into::into)
    })
}

pub fn insert_workspace(conn: &mut DbConn, ws: &WorkspaceRow) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(workspaces::table)
            .values(ws)
            .execute(c)?;
        Ok(())
    })
}

pub fn update_workspace_name(conn: &mut DbConn, ws_id: &str, new_name: &str) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::update(workspaces::table.filter(workspaces::id.eq(ws_id)))
            .set(workspaces::name.eq(new_name))
            .execute(c)?;
        Ok(())
    })
}

pub fn increment_workspace_seq(conn: &mut DbConn, ws_id: &str) -> Result<i64, ServerError> {
    with_conn!(conn, c => {
        diesel::update(workspaces::table.filter(workspaces::id.eq(ws_id)))
            .set(workspaces::current_seq.eq(workspaces::current_seq + 1))
            .execute(c)?;
        let seq = workspaces::table
            .filter(workspaces::id.eq(ws_id))
            .select(workspaces::current_seq)
            .first::<i64>(c)?;
        Ok(seq)
    })
}

pub fn get_workspace_seq(conn: &mut DbConn, ws_id: &str) -> Result<i64, ServerError> {
    with_conn!(conn, c => {
        workspaces::table
            .filter(workspaces::id.eq(ws_id))
            .select(workspaces::current_seq)
            .first::<i64>(c)
            .map_err(Into::into)
    })
}

pub fn list_all_workspaces_with_counts(conn: &mut DbConn) -> Result<Vec<(String, String, i64)>, ServerError> {
    with_conn!(conn, c => {
        let all = workspaces::table
            .select((workspaces::id, workspaces::name))
            .order_by(workspaces::name.asc())
            .load::<(String, String)>(c)?;
        let mut out = Vec::with_capacity(all.len());
        for (id, name) in all {
            let count = workspace_members::table
                .filter(workspace_members::workspace_id.eq(&id))
                .count()
                .get_result(c)?;
            out.push((id, name, count));
        }
        Ok(out)
    })
}

pub fn count_workspaces_for_user(conn: &mut DbConn, user_id: &str) -> Result<i64, ServerError> {
    with_conn!(conn, c => {
        workspace_members::table
            .filter(workspace_members::user_id.eq(user_id))
            .count()
            .get_result(c)
            .map_err(Into::into)
    })
}

pub fn count_workspace_owners(conn: &mut DbConn, ws_id: &str) -> Result<i64, ServerError> {
    with_conn!(conn, c => {
        workspace_members::table
            .filter(workspace_members::workspace_id.eq(ws_id))
            .filter(workspace_members::role.eq("Owner"))
            .count()
            .get_result(c)
            .map_err(Into::into)
    })
}

pub fn list_workspaces_for_user(conn: &mut DbConn, user_id: &str) -> Result<Vec<(WorkspaceRow, String)>, ServerError> {
    with_conn!(conn, c => {
        workspace_members::table
            .inner_join(workspaces::table)
            .filter(workspace_members::user_id.eq(user_id))
            .select((workspaces::all_columns, workspace_members::role))
            .load::<(WorkspaceRow, String)>(c)
            .map_err(Into::into)
    })
}

pub fn get_member_role(conn: &mut DbConn, ws_id: &str, uid: &str) -> Result<Option<String>, ServerError> {
    with_conn!(conn, c => {
        workspace_members::table
            .filter(workspace_members::workspace_id.eq(ws_id))
            .filter(workspace_members::user_id.eq(uid))
            .select(workspace_members::role)
            .first::<String>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn set_member_role(conn: &mut DbConn, ws_id: &str, uid: &str, r: &str) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(workspace_members::table)
            .values((
                workspace_members::workspace_id.eq(ws_id),
                workspace_members::user_id.eq(uid),
                workspace_members::role.eq(r),
            ))
            .on_conflict((workspace_members::workspace_id, workspace_members::user_id))
            .do_update()
            .set(workspace_members::role.eq(r))
            .execute(c)?;
        Ok(())
    })
}

pub fn remove_member(conn: &mut DbConn, ws_id: &str, uid: &str) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::delete(
            workspace_members::table
                .filter(workspace_members::workspace_id.eq(ws_id))
                .filter(workspace_members::user_id.eq(uid)),
        )
        .execute(c)?;
        Ok(())
    })
}

pub fn list_members_with_users(
    conn: &mut DbConn,
    ws_id: &str,
) -> Result<Vec<(WorkspaceMemberRow, UserRow)>, ServerError> {
    with_conn!(conn, c => {
        workspace_members::table
            .inner_join(users::table)
            .filter(workspace_members::workspace_id.eq(ws_id))
            .order_by(users::username.asc())
            .select((workspace_members::all_columns, users::all_columns))
            .load::<(WorkspaceMemberRow, UserRow)>(c)
            .map_err(Into::into)
    })
}

pub fn list_members_by_workspace(
    conn: &mut DbConn,
    ws_id: &str,
) -> Result<Vec<WorkspaceMemberRow>, ServerError> {
    with_conn!(conn, c => {
        workspace_members::table
            .filter(workspace_members::workspace_id.eq(ws_id))
            .order_by(workspace_members::user_id.asc())
            .load::<WorkspaceMemberRow>(c)
            .map_err(Into::into)
    })
}

// ============================================================================
// Documents
// ============================================================================

pub fn get_document(conn: &mut DbConn, doc_id: &str, ws_id: &str) -> Result<Option<DocumentRow>, ServerError> {
    with_conn!(conn, c => {
        documents::table
            .filter(documents::id.eq(doc_id))
            .filter(documents::workspace_id.eq(ws_id))
            .first::<DocumentRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn upsert_document(conn: &mut DbConn, doc: &DocumentRow) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(documents::table)
            .values(doc)
            .on_conflict(documents::id)
            .do_update()
            .set((
                documents::automerge_bytes.eq(&doc.automerge_bytes),
                documents::last_workspace_seq.eq(doc.last_workspace_seq),
            ))
            .execute(c)?;
        Ok(())
    })
}

pub fn list_documents_by_type(
    conn: &mut DbConn,
    ws_id: &str,
    etype: &str,
) -> Result<Vec<Vec<u8>>, ServerError> {
    with_conn!(conn, c => {
        documents::table
            .filter(documents::workspace_id.eq(ws_id))
            .filter(documents::entity_type.eq(etype))
            .select(documents::automerge_bytes)
            .load::<Vec<u8>>(c)
            .map_err(Into::into)
    })
}

pub fn list_documents_after_seq(
    conn: &mut DbConn,
    ws_id: &str,
    after_seq: i64,
) -> Result<Vec<(String, String)>, ServerError> {
    with_conn!(conn, c => {
        documents::table
            .filter(documents::workspace_id.eq(ws_id))
            .filter(documents::last_workspace_seq.gt(after_seq))
            .order_by(documents::last_workspace_seq.asc())
            .select((documents::id, documents::entity_type))
            .load::<(String, String)>(c)
            .map_err(Into::into)
    })
}

// ============================================================================
// Projects Index
// ============================================================================

pub fn get_last_project_sort_key(conn: &mut DbConn, ws_id: &str) -> Result<Option<String>, ServerError> {
    with_conn!(conn, c => {
        project_index::table
            .filter(project_index::workspace_id.eq(ws_id))
            .order_by(project_index::sort_key.desc())
            .select(project_index::sort_key)
            .first::<String>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn upsert_project_index(conn: &mut DbConn, p: &ProjectIndexRow) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(project_index::table)
            .values(p)
            .on_conflict(project_index::id)
            .do_update()
            .set((
                project_index::raw_parent_id.eq(&p.raw_parent_id),
                project_index::effective_parent_id.eq(&p.effective_parent_id),
                project_index::has_cycle_conflict.eq(p.has_cycle_conflict),
                project_index::name.eq(&p.name),
                project_index::description.eq(&p.description),
                project_index::status.eq(&p.status),
                project_index::priority.eq(p.priority),
                project_index::sort_key.eq(&p.sort_key),
                project_index::foreign_sync_ids_json.eq(&p.foreign_sync_ids_json),
                project_index::deleted.eq(p.deleted),
                project_index::last_workspace_seq.eq(p.last_workspace_seq),
            ))
            .execute(c)?;
        Ok(())
    })
}

pub fn get_project_index(conn: &mut DbConn, pid: &str) -> Result<Option<ProjectIndexRow>, ServerError> {
    with_conn!(conn, c => {
        project_index::table
            .filter(project_index::id.eq(pid))
            .first::<ProjectIndexRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn get_projects_batch(conn: &mut DbConn, pids: &[String]) -> Result<Vec<ProjectIndexRow>, ServerError> {
    if pids.is_empty() {
        return Ok(Vec::new());
    }
    with_conn!(conn, c => {
        project_index::table
            .filter(project_index::id.eq_any(pids))
            .load::<ProjectIndexRow>(c)
            .map_err(Into::into)
    })
}

pub fn list_projects(conn: &mut DbConn, ws_id: &str, include_deleted: bool) -> Result<Vec<ProjectIndexRow>, ServerError> {
    with_conn!(conn, c => {
        if include_deleted {
            project_index::table
                .filter(project_index::workspace_id.eq(ws_id))
                .order_by((project_index::sort_key.asc(), project_index::name.asc()))
                .load::<ProjectIndexRow>(c)
                .map_err(Into::into)
        } else {
            project_index::table
                .filter(project_index::workspace_id.eq(ws_id))
                .filter(project_index::deleted.eq(0))
                .order_by((project_index::sort_key.asc(), project_index::name.asc()))
                .load::<ProjectIndexRow>(c)
                .map_err(Into::into)
        }
    })
}

pub fn list_project_children_batch(
    conn: &mut DbConn,
    parent_ids: &[String],
) -> Result<Vec<ProjectIndexRow>, ServerError> {
    if parent_ids.is_empty() {
        return Ok(Vec::new());
    }
    with_conn!(conn, c => {
        project_index::table
            .filter(project_index::effective_parent_id.is_not_null())
            .filter(project_index::effective_parent_id.assume_not_null().eq_any(parent_ids))
            .filter(project_index::deleted.eq(0))
            .order_by((project_index::sort_key.asc(), project_index::name.asc()))
            .load::<ProjectIndexRow>(c)
            .map_err(Into::into)
    })
}

// ============================================================================
// Tasks Index & Relations
// ============================================================================

pub fn get_last_task_sort_key(conn: &mut DbConn, ws_id: &str) -> Result<Option<String>, ServerError> {
    with_conn!(conn, c => {
        task_index::table
            .filter(task_index::workspace_id.eq(ws_id))
            .order_by(task_index::sort_key.desc())
            .select(task_index::sort_key)
            .first::<String>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn upsert_task_index(conn: &mut DbConn, t: &TaskIndexRow) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(task_index::table)
            .values(t)
            .on_conflict(task_index::id)
            .do_update()
            .set((
                task_index::project_id.eq(&t.project_id),
                task_index::section_id.eq(&t.section_id),
                task_index::parent_task_id.eq(&t.parent_task_id),
                task_index::title.eq(&t.title),
                task_index::description.eq(&t.description),
                task_index::status.eq(&t.status),
                task_index::is_completed.eq(t.is_completed),
                task_index::priority.eq(t.priority),
                task_index::sort_key.eq(&t.sort_key),
                task_index::day_order.eq(t.day_order),
                task_index::is_collapsed.eq(t.is_collapsed),
                task_index::creator_id.eq(&t.creator_id),
                task_index::assignee_id.eq(&t.assignee_id),
                task_index::assigner_id.eq(&t.assigner_id),
                task_index::completed_by_id.eq(&t.completed_by_id),
                task_index::start_date.eq(&t.start_date),
                task_index::due_date.eq(&t.due_date),
                task_index::due_json.eq(&t.due_json),
                task_index::recurrence_json.eq(&t.recurrence_json),
                task_index::deadline_json.eq(&t.deadline_json),
                task_index::duration_json.eq(&t.duration_json),
                task_index::completed_at.eq(&t.completed_at),
                task_index::url.eq(&t.url),
                task_index::foreign_sync_ids_json.eq(&t.foreign_sync_ids_json),
                task_index::created_at.eq(&t.created_at),
                task_index::updated_at.eq(&t.updated_at),
                task_index::deleted.eq(t.deleted),
                task_index::last_workspace_seq.eq(t.last_workspace_seq),
            ))
            .execute(c)?;
        Ok(())
    })
}

pub fn get_task_index(conn: &mut DbConn, tid: &str) -> Result<Option<TaskIndexRow>, ServerError> {
    with_conn!(conn, c => {
        task_index::table
            .filter(task_index::id.eq(tid))
            .first::<TaskIndexRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn get_tasks_batch(conn: &mut DbConn, tids: &[String]) -> Result<Vec<TaskIndexRow>, ServerError> {
    if tids.is_empty() {
        return Ok(Vec::new());
    }
    with_conn!(conn, c => {
        task_index::table
            .filter(task_index::id.eq_any(tids))
            .load::<TaskIndexRow>(c)
            .map_err(Into::into)
    })
}

pub fn list_tasks(conn: &mut DbConn, ws_id: &str, include_deleted: bool) -> Result<Vec<TaskIndexRow>, ServerError> {
    with_conn!(conn, c => {
        if include_deleted {
            task_index::table
                .filter(task_index::workspace_id.eq(ws_id))
                .order_by((
                    task_index::sort_key.asc(),
                    task_index::id.asc(),
                ))
                .load::<TaskIndexRow>(c)
                .map_err(Into::into)
        } else {
            task_index::table
                .filter(task_index::workspace_id.eq(ws_id))
                .filter(task_index::deleted.eq(0))
                .order_by((
                    task_index::sort_key.asc(),
                    task_index::id.asc(),
                ))
                .load::<TaskIndexRow>(c)
                .map_err(Into::into)
        }
    })
}

pub fn list_subtasks_batch(conn: &mut DbConn, parent_ids: &[String]) -> Result<Vec<TaskIndexRow>, ServerError> {
    if parent_ids.is_empty() {
        return Ok(Vec::new());
    }
    with_conn!(conn, c => {
        task_index::table
            .filter(task_index::parent_task_id.is_not_null())
            .filter(task_index::parent_task_id.assume_not_null().eq_any(parent_ids))
            .filter(task_index::deleted.eq(0))
            .order_by((task_index::sort_key.asc(), task_index::created_at.asc()))
            .load::<TaskIndexRow>(c)
            .map_err(Into::into)
    })
}

pub fn list_project_tasks_batch(conn: &mut DbConn, project_ids: &[String]) -> Result<Vec<TaskIndexRow>, ServerError> {
    if project_ids.is_empty() {
        return Ok(Vec::new());
    }
    with_conn!(conn, c => {
        task_index::table
            .filter(task_index::project_id.is_not_null())
            .filter(task_index::project_id.assume_not_null().eq_any(project_ids))
            .filter(task_index::deleted.eq(0))
            .order_by((task_index::sort_key.asc(), task_index::created_at.asc()))
            .load::<TaskIndexRow>(c)
            .map_err(Into::into)
    })
}

pub fn replace_task_tags(conn: &mut DbConn, tid: &str, tags: &[String]) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::delete(task_tags::table.filter(task_tags::task_id.eq(tid))).execute(c)?;
        for t in tags {
            diesel::insert_into(task_tags::table)
                .values((task_tags::task_id.eq(tid), task_tags::tag_id.eq(t)))
                .execute(c)?;
        }
        Ok(())
    })
}

pub fn replace_task_labels(conn: &mut DbConn, tid: &str, labels: &[String]) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::delete(task_labels::table.filter(task_labels::task_id.eq(tid))).execute(c)?;
        for l in labels {
            diesel::insert_into(task_labels::table)
                .values((task_labels::task_id.eq(tid), task_labels::label.eq(l)))
                .execute(c)?;
        }
        Ok(())
    })
}

pub fn replace_task_assignees(conn: &mut DbConn, tid: &str, assignees: &[String]) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::delete(task_assignees::table.filter(task_assignees::task_id.eq(tid))).execute(c)?;
        for u in assignees {
            diesel::insert_into(task_assignees::table)
                .values((task_assignees::task_id.eq(tid), task_assignees::user_id.eq(u)))
                .execute(c)?;
        }
        Ok(())
    })
}

pub fn get_task_tags(conn: &mut DbConn, tid: &str) -> Result<Vec<String>, ServerError> {
    with_conn!(conn, c => {
        task_tags::table
            .filter(task_tags::task_id.eq(tid))
            .order_by(task_tags::tag_id.asc())
            .select(task_tags::tag_id)
            .load::<String>(c)
            .map_err(Into::into)
    })
}

pub fn get_task_labels(conn: &mut DbConn, tid: &str) -> Result<Vec<String>, ServerError> {
    with_conn!(conn, c => {
        task_labels::table
            .filter(task_labels::task_id.eq(tid))
            .order_by(task_labels::label.asc())
            .select(task_labels::label)
            .load::<String>(c)
            .map_err(Into::into)
    })
}

pub fn get_task_assignees(conn: &mut DbConn, tid: &str) -> Result<Vec<String>, ServerError> {
    with_conn!(conn, c => {
        task_assignees::table
            .filter(task_assignees::task_id.eq(tid))
            .order_by(task_assignees::user_id.asc())
            .select(task_assignees::user_id)
            .load::<String>(c)
            .map_err(Into::into)
    })
}

pub fn get_task_tags_batch(
    conn: &mut DbConn,
    tids: &[String],
) -> Result<std::collections::HashMap<String, Vec<String>>, ServerError> {
    let mut map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    if tids.is_empty() {
        return Ok(map);
    }
    for chunk in tids.chunks(500) {
        let rows: Vec<(String, String)> = with_conn!(conn, c => {
            task_tags::table
                .filter(task_tags::task_id.eq_any(chunk))
                .order_by(task_tags::tag_id.asc())
                .select((task_tags::task_id, task_tags::tag_id))
                .load::<(String, String)>(c)
                .map_err(ServerError::from)
        })?;
        for (tid, tag_id) in rows {
            map.entry(tid).or_default().push(tag_id);
        }
    }
    Ok(map)
}

pub fn get_task_labels_batch(
    conn: &mut DbConn,
    tids: &[String],
) -> Result<std::collections::HashMap<String, Vec<String>>, ServerError> {
    let mut map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    if tids.is_empty() {
        return Ok(map);
    }
    for chunk in tids.chunks(500) {
        let rows: Vec<(String, String)> = with_conn!(conn, c => {
            task_labels::table
                .filter(task_labels::task_id.eq_any(chunk))
                .order_by(task_labels::label.asc())
                .select((task_labels::task_id, task_labels::label))
                .load::<(String, String)>(c)
                .map_err(ServerError::from)
        })?;
        for (tid, label) in rows {
            map.entry(tid).or_default().push(label);
        }
    }
    Ok(map)
}

pub fn get_task_assignees_batch(
    conn: &mut DbConn,
    tids: &[String],
) -> Result<std::collections::HashMap<String, Vec<String>>, ServerError> {
    let mut map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    if tids.is_empty() {
        return Ok(map);
    }
    for chunk in tids.chunks(500) {
        let rows: Vec<(String, String)> = with_conn!(conn, c => {
            task_assignees::table
                .filter(task_assignees::task_id.eq_any(chunk))
                .order_by(task_assignees::user_id.asc())
                .select((task_assignees::task_id, task_assignees::user_id))
                .load::<(String, String)>(c)
                .map_err(ServerError::from)
        })?;
        for (tid, uid) in rows {
            map.entry(tid).or_default().push(uid);
        }
    }
    Ok(map)
}

// ============================================================================
// Workspace Labels
// ============================================================================

pub fn list_workspace_labels(conn: &mut DbConn, ws_id: &str) -> Result<Vec<WorkspaceLabelRow>, ServerError> {
    with_conn!(conn, c => {
        workspace_labels::table
            .filter(workspace_labels::workspace_id.eq(ws_id))
            .order_by(workspace_labels::name.asc())
            .load::<WorkspaceLabelRow>(c)
            .map_err(Into::into)
    })
}

pub fn upsert_workspace_label(
    conn: &mut DbConn,
    ws_id: &str,
    name: &str,
    color: Option<&str>,
) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(workspace_labels::table)
            .values((
                workspace_labels::workspace_id.eq(ws_id),
                workspace_labels::name.eq(name),
                workspace_labels::color.eq(color),
            ))
            .on_conflict((workspace_labels::workspace_id, workspace_labels::name))
            .do_update()
            .set(workspace_labels::color.eq(color))
            .execute(c)?;
        Ok(())
    })
}

pub fn delete_workspace_label(
    conn: &mut DbConn,
    ws_id: &str,
    name: &str,
) -> Result<bool, ServerError> {
    with_conn!(conn, c => {
        let count = diesel::delete(
            workspace_labels::table
                .filter(workspace_labels::workspace_id.eq(ws_id))
                .filter(workspace_labels::name.eq(name)),
        )
        .execute(c)?;
        Ok(count > 0)
    })
}

// ============================================================================
// Workspace Saved Filters
// ============================================================================

pub fn list_workspace_filters(conn: &mut DbConn, ws_id: &str) -> Result<Vec<WorkspaceFilterRow>, ServerError> {
    with_conn!(conn, c => {
        workspace_filters::table
            .filter(workspace_filters::workspace_id.eq(ws_id))
            .order_by((
                workspace_filters::sort_key.asc(),
                workspace_filters::created_at.asc(),
                workspace_filters::name.asc(),
            ))
            .load::<WorkspaceFilterRow>(c)
            .map_err(Into::into)
    })
}

pub fn get_last_filter_sort_key(conn: &mut DbConn, ws_id: &str) -> Result<Option<String>, ServerError> {
    with_conn!(conn, c => {
        workspace_filters::table
            .filter(workspace_filters::workspace_id.eq(ws_id))
            .filter(workspace_filters::sort_key.ne(""))
            .order_by(workspace_filters::sort_key.desc())
            .select(workspace_filters::sort_key)
            .first::<String>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn get_workspace_filter(
    conn: &mut DbConn,
    ws_id: &str,
    filter_id: &str,
) -> Result<Option<WorkspaceFilterRow>, ServerError> {
    with_conn!(conn, c => {
        workspace_filters::table
            .filter(workspace_filters::workspace_id.eq(ws_id))
            .filter(workspace_filters::id.eq(filter_id))
            .first::<WorkspaceFilterRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn insert_workspace_filter(conn: &mut DbConn, row: &WorkspaceFilterRow) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::insert_into(workspace_filters::table)
            .values(row)
            .execute(c)?;
        Ok(())
    })
}

pub fn update_workspace_filter_row(
    conn: &mut DbConn,
    ws_id: &str,
    filter_id: &str,
    name: &str,
    query: &str,
    color: Option<&str>,
    sort_key: &str,
    updated_at: &str,
) -> Result<usize, ServerError> {
    with_conn!(conn, c => {
        diesel::update(
            workspace_filters::table
                .filter(workspace_filters::workspace_id.eq(ws_id))
                .filter(workspace_filters::id.eq(filter_id)),
        )
        .set((
            workspace_filters::name.eq(name),
            workspace_filters::query.eq(query),
            workspace_filters::color.eq(color),
            workspace_filters::sort_key.eq(sort_key),
            workspace_filters::updated_at.eq(updated_at),
        ))
        .execute(c)
        .map_err(Into::into)
    })
}

pub fn delete_workspace_filter_row(
    conn: &mut DbConn,
    ws_id: &str,
    filter_id: &str,
) -> Result<bool, ServerError> {
    with_conn!(conn, c => {
        let count = diesel::delete(
            workspace_filters::table
                .filter(workspace_filters::workspace_id.eq(ws_id))
                .filter(workspace_filters::id.eq(filter_id)),
        )
        .execute(c)?;
        Ok(count > 0)
    })
}

pub fn get_status_counts(conn: &mut DbConn) -> Result<(i64, i64, i64, i64), ServerError> {
    with_conn!(conn, c => {
        let users_c: i64 = users::table.count().get_result(c)?;
        let ws_c: i64 = workspaces::table.count().get_result(c)?;
        let open_c: i64 = task_index::table
            .filter(task_index::is_completed.eq(0))
            .filter(task_index::deleted.eq(0))
            .count()
            .get_result(c)?;
        let done_c: i64 = task_index::table
            .filter(task_index::is_completed.eq(1))
            .filter(task_index::deleted.eq(0))
            .count()
            .get_result(c)?;
        Ok((users_c, ws_c, open_c, done_c))
    })
}

// ============================================================================
// CLI Queries
// ============================================================================

pub fn find_cli_actor(conn: &mut DbConn, req_user: Option<&str>) -> Result<Option<UserRow>, ServerError> {
    if let Some(req) = req_user {
        let clean = req.trim().to_lowercase();
        return with_conn!(conn, c => {
            users::table
                .filter(
                    users::id.eq(req)
                        .or(lower(users::username).eq(&clean))
                        .or(users::email.is_not_null().and(lower(users::email.assume_not_null()).eq(&clean))),
                )
                .first::<UserRow>(c)
                .optional()
                .map_err(Into::into)
        });
    }
    with_conn!(conn, c => {
        users::table
            .filter(users::is_active.eq(1))
            .order_by((users::is_admin.desc(), users::created_at.asc()))
            .first::<UserRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn find_cli_workspace(
    conn: &mut DbConn,
    actor_id: &str,
    req_ws: Option<&str>,
) -> Result<Option<WorkspaceRow>, ServerError> {
    if let Some(req) = req_ws {
        let clean = req.trim().to_lowercase();
        return with_conn!(conn, c => {
            workspaces::table
                .filter(workspaces::id.eq(req).or(lower(workspaces::name).eq(&clean)))
                .first::<WorkspaceRow>(c)
                .optional()
                .map_err(Into::into)
        });
    }
    // Check default workspace first
    if let Some(user) = get_user_by_id(conn, actor_id)? {
        if let Some(ws) = get_workspace(conn, &user.default_workspace_id)? {
            return Ok(Some(ws));
        }
    }
    // Fallback to first member workspace
    with_conn!(conn, c => {
        workspace_members::table
            .inner_join(workspaces::table)
            .filter(workspace_members::user_id.eq(actor_id))
            .order_by(workspaces::name.asc())
            .select(workspaces::all_columns)
            .first::<WorkspaceRow>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn find_task_by_id_prefix(
    conn: &mut DbConn,
    id_or_prefix: &str,
) -> Result<Vec<TaskIndexRow>, ServerError> {
    let clean = id_or_prefix.trim();
    if let Some(full) = get_task_index(conn, clean)? {
        return Ok(vec![full]);
    }
    let pattern = format!("{clean}%");
    with_conn!(conn, c => {
        task_index::table
            .filter(task_index::id.like(pattern))
            .limit(2)
            .load::<TaskIndexRow>(c)
            .map_err(Into::into)
    })
}

pub fn find_project_by_id_prefix(
    conn: &mut DbConn,
    id_or_prefix: &str,
) -> Result<Vec<ProjectIndexRow>, ServerError> {
    let clean = id_or_prefix.trim();
    if let Some(full) = get_project_index(conn, clean)? {
        return Ok(vec![full]);
    }
    let pattern = format!("{clean}%");
    with_conn!(conn, c => {
        project_index::table
            .filter(project_index::id.like(pattern))
            .limit(2)
            .load::<ProjectIndexRow>(c)
            .map_err(Into::into)
    })
}

pub fn replace_entity_foreign_ids(
    conn: &mut DbConn,
    ws_id: &str,
    eid: &str,
    entries: &[EntityForeignIdRow],
) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::delete(
            entity_foreign_ids::table
                .filter(entity_foreign_ids::workspace_id.eq(ws_id))
                .filter(entity_foreign_ids::entity_id.eq(eid)),
        )
        .execute(c)?;

        for entry in entries {
            diesel::insert_into(entity_foreign_ids::table)
                .values(entry)
                .on_conflict((
                    entity_foreign_ids::workspace_id,
                    entity_foreign_ids::entity_type,
                    entity_foreign_ids::service,
                    entity_foreign_ids::foreign_id,
                ))
                .do_update()
                .set((
                    entity_foreign_ids::entity_id.eq(diesel::dsl::sql("excluded.entity_id")),
                    entity_foreign_ids::raw_json.eq(diesel::dsl::sql("excluded.raw_json")),
                    entity_foreign_ids::updated_at.eq(diesel::dsl::sql("excluded.updated_at")),
                ))
                .execute(c)?;
        }
        Ok(())
    })
}

pub fn delete_entity_foreign_ids(
    conn: &mut DbConn,
    ws_id: &str,
    eid: &str,
) -> Result<(), ServerError> {
    with_conn!(conn, c => {
        diesel::delete(
            entity_foreign_ids::table
                .filter(entity_foreign_ids::workspace_id.eq(ws_id))
                .filter(entity_foreign_ids::entity_id.eq(eid)),
        )
        .execute(c)?;
        Ok(())
    })
}

pub fn find_entity_by_foreign_id(
    conn: &mut DbConn,
    ws_id: &str,
    etype: &str,
    srv: &str,
    fid: &str,
) -> Result<Option<String>, ServerError> {
    with_conn!(conn, c => {
        entity_foreign_ids::table
            .filter(entity_foreign_ids::workspace_id.eq(ws_id))
            .filter(entity_foreign_ids::entity_type.eq(etype))
            .filter(entity_foreign_ids::service.eq(srv))
            .filter(entity_foreign_ids::foreign_id.eq(fid))
            .select(entity_foreign_ids::entity_id)
            .first::<String>(c)
            .optional()
            .map_err(Into::into)
    })
}

pub fn list_foreign_ids_for_workspace(
    conn: &mut DbConn,
    ws_id: &str,
) -> Result<Vec<(String, String, String, String)>, ServerError> {
    with_conn!(conn, c => {
        entity_foreign_ids::table
            .filter(entity_foreign_ids::workspace_id.eq(ws_id))
            .select((
                entity_foreign_ids::entity_type,
                entity_foreign_ids::service,
                entity_foreign_ids::foreign_id,
                entity_foreign_ids::entity_id,
            ))
            .load::<(String, String, String, String)>(c)
            .map_err(Into::into)
    })
}
