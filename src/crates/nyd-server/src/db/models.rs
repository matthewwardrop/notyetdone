use diesel::prelude::*;
use crate::db::schema::*;

#[derive(Debug, Clone, Queryable, Selectable, Insertable, AsChangeset)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct UserRow {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub email: Option<String>,
    pub password_hash: Option<String>,
    pub default_workspace_id: String,
    pub created_at: String,
    pub is_admin: i32,
    pub is_active: i32,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = api_tokens)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ApiTokenRow {
    pub token_hash: String,
    pub token_prefix: String,
    pub user_id: String,
    pub name: String,
    pub created_at: String,
    pub revoked_at: Option<String>,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = workspaces)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct WorkspaceRow {
    pub id: String,
    pub name: String,
    pub current_seq: i64,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = workspace_members)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct WorkspaceMemberRow {
    pub workspace_id: String,
    pub user_id: String,
    pub role: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = documents)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct DocumentRow {
    pub id: String,
    pub workspace_id: String,
    pub entity_type: String,
    pub automerge_bytes: Vec<u8>,
    pub last_workspace_seq: i64,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = project_index)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ProjectIndexRow {
    pub id: String,
    pub workspace_id: String,
    pub raw_parent_id: Option<String>,
    pub effective_parent_id: Option<String>,
    pub has_cycle_conflict: i32,
    pub name: String,
    pub description: String,
    pub status: String,
    pub priority: Option<i32>,
    pub sort_key: String,
    pub foreign_sync_ids_json: String,
    pub deleted: i32,
    pub last_workspace_seq: i64,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = task_index)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct TaskIndexRow {
    pub id: String,
    pub workspace_id: String,
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub parent_task_id: Option<String>,
    pub title: String,
    pub description: String,
    pub status: String,
    pub is_completed: i32,
    pub priority: Option<i32>,
    pub sort_key: String,
    pub day_order: Option<i32>,
    pub is_collapsed: i32,
    pub creator_id: Option<String>,
    pub assignee_id: Option<String>,
    pub assigner_id: Option<String>,
    pub completed_by_id: Option<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub due_json: Option<String>,
    pub recurrence_json: Option<String>,
    pub deadline_json: Option<String>,
    pub duration_json: Option<String>,
    pub completed_at: Option<String>,
    pub url: Option<String>,
    pub foreign_sync_ids_json: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted: i32,
    pub last_workspace_seq: i64,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = task_tags)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct TaskTagRow {
    pub task_id: String,
    pub tag_id: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = task_labels)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct TaskLabelRow {
    pub task_id: String,
    pub label: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = task_assignees)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct TaskAssigneeRow {
    pub task_id: String,
    pub user_id: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = workspace_labels)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct WorkspaceLabelRow {
    pub workspace_id: String,
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable, serde::Serialize, serde::Deserialize)]
#[diesel(table_name = workspace_filters)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct WorkspaceFilterRow {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub query: String,
    pub color: Option<String>,
    pub sort_key: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = server_config)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ServerConfigRow {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = entity_foreign_ids)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct EntityForeignIdRow {
    pub workspace_id: String,
    pub entity_type: String,
    pub service: String,
    pub foreign_id: String,
    pub entity_id: String,
    pub raw_json: String,
    pub updated_at: String,
}
