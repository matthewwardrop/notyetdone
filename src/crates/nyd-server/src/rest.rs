use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use nyd_core::{ProjectView, TaskView, UpdateTaskInput};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ServerError;
use crate::router::AppState;
use crate::store::{ServerStore, ServerWorkspaceStore};
use crate::graphql::GqlWorkspace;
use crate::types::{
    AdminUserView, ApiTokenView, CreatedApiToken, GqlSavedFilter,
    MeView, RegisteredUserResponse, ServerConfigView, WorkspaceMemberDetailView, WorkspaceRole,
};

#[derive(Serialize)]
pub struct AuthStatusResponse {
    pub total_users: i64,
    pub needs_setup: bool,
    pub allow_registration: bool,
}

pub async fn rest_auth_status(
    State(state): State<AppState>,
) -> Result<Json<AuthStatusResponse>, ServerError> {
    let count = state.store.count_users()?;
    let allow_reg = state.store.is_registration_allowed()?;
    Ok(Json(AuthStatusResponse {
        total_users: count,
        needs_setup: count == 0,
        allow_registration: allow_reg,
    }))
}

#[derive(Deserialize)]
pub struct RestLoginBody {
    pub username: Option<String>,
    pub password: Option<String>,
    pub token: Option<String>,
    pub token_name: Option<String>,
}

pub async fn rest_login(
    State(state): State<AppState>,
    Json(body): Json<RestLoginBody>,
) -> Result<Json<RegisteredUserResponse>, ServerError> {
    if let Some(raw_token) = body.token.as_deref().filter(|t| !t.trim().is_empty()) {
        let user_id = state.store.authenticate_token(raw_token)?;
        let me = state.store.get_me(user_id)?;
        let ws_id = Uuid::parse_str(&me.default_workspace_id)
            .map_err(|e| ServerError::BadRequest(e.to_string()))?;
        let ws_name = state
            .store
            .list_workspaces(user_id)?
            .into_iter()
            .find(|w| w.id == ws_id)
            .map(|w| w.name)
            .unwrap_or_else(|| format!("{}'s Workspace", me.display_name));
        return Ok(Json(RegisteredUserResponse {
            user: me,
            default_workspace: GqlWorkspace {
                id: ws_id.to_string(),
                name: ws_name,
            },
            api_token: raw_token.trim().to_string(),
        }));
    }

    let username = body.username.as_deref().unwrap_or("").trim();
    let password = body.password.as_deref().unwrap_or("").trim();
    if username.is_empty() {
        return Err(ServerError::BadRequest("username or token is required".into()));
    }
    let res = state.store.login_user(username, password, body.token_name.as_deref())?;
    Ok(Json(res))
}

#[derive(Deserialize)]
pub struct RestRegisterUserBody {
    pub username: String,
    pub password: Option<String>,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub token_name: Option<String>,
}

pub async fn rest_register_user(
    State(state): State<AppState>,
    Json(body): Json<RestRegisterUserBody>,
) -> Result<Json<RegisteredUserResponse>, ServerError> {
    let display = body.display_name.as_deref().unwrap_or(&body.username);
    let res = state.store.register_user_with_password(
        &body.username,
        display,
        body.email.as_deref(),
        body.password.as_deref(),
        body.token_name.as_deref(),
    )?;
    Ok(Json(res))
}

pub async fn rest_admin_list_users(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<AdminUserView>>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    Ok(Json(state.store.list_all_users(actor_id)?))
}

#[derive(Deserialize)]
pub struct RestAdminCreateUserBody {
    pub username: String,
    pub password: Option<String>,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub is_admin: Option<bool>,
    pub token_name: Option<String>,
}

pub async fn rest_admin_create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RestAdminCreateUserBody>,
) -> Result<Json<RegisteredUserResponse>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let display = body.display_name.as_deref().unwrap_or(&body.username);
    let res = state.store.admin_create_user(
        actor_id,
        &body.username,
        display,
        body.email.as_deref(),
        body.password.as_deref(),
        body.token_name.as_deref(),
        body.is_admin.unwrap_or(false),
    )?;
    Ok(Json(res))
}

#[derive(Deserialize)]
pub struct RestAdminUpdateUserBody {
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub is_admin: Option<bool>,
    pub is_active: Option<bool>,
    pub password: Option<String>,
}

pub async fn rest_admin_update_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_user_id): Path<Uuid>,
    Json(body): Json<RestAdminUpdateUserBody>,
) -> Result<Json<AdminUserView>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let res = state.store.admin_update_user(
        actor_id,
        target_user_id,
        body.display_name,
        body.email,
        body.is_admin,
        body.is_active,
        body.password,
    )?;
    Ok(Json(res))
}

#[derive(Deserialize)]
pub struct RestAdminSetPasswordBody {
    pub password: String,
}

pub async fn rest_admin_set_user_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_user_id): Path<Uuid>,
    Json(body): Json<RestAdminSetPasswordBody>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    state.store.admin_set_user_password(
        actor_id,
        target_user_id,
        &body.password,
    )?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct RestChangePasswordBody {
    pub current_password: Option<String>,
    pub new_password: String,
}

pub async fn rest_change_my_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RestChangePasswordBody>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    state.store.change_user_password(
        actor_id,
        body.current_password.as_deref(),
        &body.new_password,
    )?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn rest_admin_delete_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_user_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    state.store.admin_delete_user(actor_id, target_user_id)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct RestAdminCreateTokenBody {
    pub name: Option<String>,
}

pub async fn rest_admin_create_user_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_user_id): Path<Uuid>,
    Json(body): Json<RestAdminCreateTokenBody>,
) -> Result<Json<CreatedApiToken>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let res = state.store.admin_create_token_for_user(
        actor_id,
        target_user_id,
        body.name.as_deref(),
    )?;
    Ok(Json(res))
}

#[derive(Deserialize, Clone, Debug)]
pub struct RestUpdateServerConfigBody {
    pub allow_registration: Option<bool>,
}

pub async fn rest_admin_get_config(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ServerConfigView>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    Ok(Json(state.store.get_admin_config(actor_id)?))
}

pub async fn rest_admin_update_config(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RestUpdateServerConfigBody>,
) -> Result<Json<ServerConfigView>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let allow = body.allow_registration.unwrap_or(true);
    Ok(Json(state.store.set_registration_allowed(actor_id, allow)?))
}

#[derive(Serialize)]
pub struct RestMeResponse {
    pub user: MeView,
    pub workspaces: Vec<RestWorkspaceView>,
}

pub async fn rest_get_me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<RestMeResponse>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let user = state.store.get_me(actor_id)?;
    let workspaces = state.store.list_workspaces(actor_id)?;
    Ok(Json(RestMeResponse { user, workspaces }))
}

#[derive(Deserialize)]
pub struct RestCreateTokenBody {
    pub name: String,
}

pub async fn rest_list_my_tokens(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<ApiTokenView>>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    Ok(Json(state.store.list_api_tokens(actor_id)?))
}

pub async fn rest_create_my_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RestCreateTokenBody>,
) -> Result<Json<CreatedApiToken>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    Ok(Json(state.store.create_api_token(actor_id, &body.name)?))
}

pub async fn rest_list_workspaces(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<RestWorkspaceView>>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let list = state.store.list_workspaces(actor_id)?;
    Ok(Json(list))
}

#[derive(Deserialize)]
pub struct RestCreateWorkspaceBody {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestWorkspaceView {
    pub id: Uuid,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<WorkspaceRole>,
}

pub async fn rest_create_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RestCreateWorkspaceBody>,
) -> Result<Json<RestWorkspaceView>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let ws_id = state.store.create_workspace(actor_id, &body.name)?;
    Ok(Json(RestWorkspaceView {
        id: ws_id,
        name: body.name,
        role: Some(WorkspaceRole::Owner),
    }))
}

pub async fn rest_list_workspace_members(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ws_id): Path<Uuid>,
) -> Result<Json<Vec<WorkspaceMemberDetailView>>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let members = state.store.list_workspace_members_detail(actor_id, ws_id)?;
    Ok(Json(members))
}

#[derive(Deserialize)]
pub struct RestAddOrInviteMemberBody {
    pub identifier: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    pub user_id: Option<Uuid>,
    pub role: Option<String>,
}

pub async fn rest_add_or_invite_workspace_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ws_id): Path<Uuid>,
    Json(body): Json<RestAddOrInviteMemberBody>,
) -> Result<Json<WorkspaceMemberDetailView>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let role = match body.role.as_deref() {
        Some(r) => WorkspaceRole::parse(r)?,
        None => WorkspaceRole::Editor,
    };
    let ident = body
        .identifier
        .or(body.username)
        .or(body.email)
        .or_else(|| body.user_id.map(|u| u.to_string()))
        .ok_or_else(|| {
            ServerError::BadRequest("Please provide username, email, or user_id".into())
        })?;

    let member = state
        .store
        .invite_workspace_member(actor_id, ws_id, &ident, role)?;
    Ok(Json(member))
}

#[derive(Deserialize)]
pub struct RestUpdateMemberRoleBody {
    pub role: String,
}

pub async fn rest_update_workspace_member_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, target_user_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<RestUpdateMemberRoleBody>,
) -> Result<Json<WorkspaceMemberDetailView>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let role = WorkspaceRole::parse(&body.role)?;
    let member = state
        .store
        .update_workspace_member_role_detail(actor_id, ws_id, target_user_id, role)?;
    Ok(Json(member))
}

pub async fn rest_remove_workspace_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, target_user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    state
        .store
        .remove_workspace_member_detail(actor_id, ws_id, target_user_id)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub fn extract_actor_id(store: &ServerStore, headers: &HeaderMap) -> Result<Uuid, ServerError> {
    if let Some(auth_hdr) = headers.get("authorization") {
        let auth_str = auth_hdr
            .to_str()
            .map_err(|_| ServerError::Unauthorized("invalid authorization header".into()))?;
        let token = auth_str
            .strip_prefix("Bearer ")
            .or_else(|| auth_str.strip_prefix("bearer "))
            .unwrap_or(auth_str)
            .trim();
        return store.authenticate_token(token);
    }

    if let Some(api_key_hdr) = headers.get("x-api-key") {
        let token = api_key_hdr
            .to_str()
            .map_err(|_| ServerError::Unauthorized("invalid x-api-key header".into()))?;
        return store.authenticate_token(token);
    }

    if let Some(hdr) = headers.get("x-user-id") {
        let val = hdr
            .to_str()
            .map_err(|_| ServerError::Unauthorized("invalid x-user-id header".into()))?;
        let uid = Uuid::parse_str(val).map_err(|e| ServerError::Unauthorized(e.to_string()))?;
        if !store.is_user_active(uid)? {
            return Err(ServerError::Unauthorized("user account is deactivated".into()));
        }
        return Ok(uid);
    }

    Err(ServerError::Unauthorized(
        "authentication required: please log in or provide an API token".into(),
    ))
}

#[derive(Deserialize)]
pub struct RestCreateTaskBody {
    pub project_id: Option<Uuid>,
    pub title: String,
    pub description: String,
    pub priority: Option<i16>,
}

#[derive(Deserialize)]
pub struct RestPatchTaskBody {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub priority: Option<i16>,
    #[serde(default)]
    pub add_tags: Vec<String>,
    #[serde(default)]
    pub remove_tags: Vec<String>,
}

#[derive(Deserialize, Default)]
pub struct RestListTasksQuery {
    pub filter: Option<String>,
    pub tz_offset: Option<i32>,
}

pub async fn rest_list_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ws_id): Path<Uuid>,
    Query(query): Query<RestListTasksQuery>,
) -> Result<Json<Vec<TaskView>>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let tasks = match query.filter.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(f) => state.store.filter_tasks(actor_id, ws_id, f, query.tz_offset)?,
        None => state.store.list_tasks(actor_id, ws_id)?,
    };
    Ok(Json(tasks))
}

#[derive(Deserialize)]
pub struct RestCreateFilterBody {
    pub name: String,
    pub query: String,
    pub color: Option<String>,
}

#[derive(Deserialize)]
pub struct RestPatchFilterBody {
    pub name: Option<String>,
    pub query: Option<String>,
    pub color: Option<String>,
}

pub async fn rest_list_filters(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ws_id): Path<Uuid>,
) -> Result<Json<Vec<GqlSavedFilter>>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let filters = state.store.list_workspace_filters(actor_id, ws_id, None)?;
    Ok(Json(filters))
}

pub async fn rest_create_filter(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ws_id): Path<Uuid>,
    Json(body): Json<RestCreateFilterBody>,
) -> Result<(StatusCode, Json<GqlSavedFilter>), ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let created = state.store.create_workspace_filter(
        actor_id,
        ws_id,
        &body.name,
        &body.query,
        body.color.as_deref(),
    )?;
    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn rest_patch_filter(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, filter_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<RestPatchFilterBody>,
) -> Result<Json<GqlSavedFilter>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let updated = state.store.update_workspace_filter(
        actor_id,
        ws_id,
        filter_id,
        body.name.as_deref(),
        body.query.as_deref(),
        body.color.as_deref(),
    )?;
    Ok(Json(updated))
}

pub async fn rest_delete_filter(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, filter_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let deleted = state.store.delete_workspace_filter(actor_id, ws_id, filter_id)?;
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ServerError::NotFound("saved filter not found".into()))
    }
}

pub async fn rest_list_projects(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ws_id): Path<Uuid>,
) -> Result<Json<Vec<ProjectView>>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let projects = state.store.list_projects(actor_id, ws_id)?;
    Ok(Json(projects))
}

pub async fn rest_create_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ws_id): Path<Uuid>,
    Json(body): Json<RestCreateTaskBody>,
) -> Result<Json<TaskView>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let view = state.store.command_create_task(
        actor_id,
        ws_id,
        body.project_id,
        &body.title,
        &body.description,
        body.priority,
    )?;
    Ok(Json(view))
}

pub async fn rest_patch_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, task_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<RestPatchTaskBody>,
) -> Result<Json<TaskView>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let view = state.store.command_update_task(
        actor_id,
        UpdateTaskInput {
            workspace_id: ws_id.to_string(),
            task_id: task_id.to_string(),
            title: body.title,
            description: body.description,
            status: body.status,
            priority: body.priority,
            add_tags: body.add_tags,
            remove_tags: body.remove_tags,
            ..Default::default()
        },
    )?;
    Ok(Json(view))
}

pub async fn rest_delete_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, task_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    state.store.command_delete_task(actor_id, ws_id, task_id, None)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn rest_delete_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, project_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    state.store.command_delete_project(actor_id, ws_id, project_id, None)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn rest_restore_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, task_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<TaskView>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let view = state.store.command_restore_task(actor_id, ws_id, task_id)?;
    Ok(Json(view))
}

async fn fetch_todoist_paged(
    client: &reqwest::Client,
    endpoint: &str,
    token: &str,
) -> Result<Vec<serde_json::Value>, ServerError> {
    let mut all_items = Vec::new();
    let mut cursor: Option<String> = None;

    loop {
        let mut req = client.get(endpoint).bearer_auth(token);
        if let Some(ref c) = cursor {
            req = req.query(&[("cursor", c)]);
        }

        let resp = req
            .send()
            .await
            .map_err(|e| ServerError::BadRequest(format!("Failed to connect to Todoist API: {e}")))?;

        if !resp.status().is_success() {
            let err_body = resp.text().await.unwrap_or_default();
            return Err(ServerError::BadRequest(format!(
                "Todoist API error fetching {endpoint}: {err_body}"
            )));
        }

        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ServerError::BadRequest(format!("Failed to parse Todoist response from {endpoint}: {e}")))?;

        if let Some(results) = body.get("results").and_then(|r| r.as_array()) {
            all_items.extend(results.iter().cloned());
            if let Some(next_cursor) = body.get("next_cursor").and_then(|c| c.as_str()) {
                if !next_cursor.is_empty() {
                    cursor = Some(next_cursor.to_string());
                    continue;
                }
            }
        } else if let Some(items) = body.as_array() {
            all_items.extend(items.iter().cloned());
        } else {
            all_items.push(body);
        }
        break;
    }

    Ok(all_items)
}

async fn fetch_todoist_api_bytes(token: &str) -> Result<Vec<u8>, ServerError> {
    let http = reqwest::Client::new();
    let projects = fetch_todoist_paged(&http, "https://api.todoist.com/api/v1/projects", token).await?;
    let tasks = fetch_todoist_paged(&http, "https://api.todoist.com/api/v1/tasks", token).await?;

    let combined = serde_json::json!({
        "projects": projects,
        "tasks": tasks,
    });

    serde_json::to_vec(&combined)
        .map_err(|e| ServerError::BadRequest(format!("Failed to serialize Todoist payload: {e}")))
}

pub async fn rest_import_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, format)): Path<(Uuid, String)>,
    body: axum::body::Bytes,
) -> Result<Json<nyd_core::plugins::ImportResult>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let registry = nyd_core::plugins::PluginRegistry::new();
    let importer = registry
        .get_importer(&format)
        .ok_or_else(|| ServerError::BadRequest(format!("Unsupported import format: {format}")))?;

    let payload_bytes = if format == "todoist" {
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&body) {
            let token_opt = val
                .get("api_token")
                .or_else(|| val.get("token"))
                .and_then(|t| t.as_str());
            if let Some(token) = token_opt {
                fetch_todoist_api_bytes(token).await?
            } else {
                body.to_vec()
            }
        } else {
            body.to_vec()
        }
    } else {
        body.to_vec()
    };

    let store = ServerWorkspaceStore {
        store: &state.store,
        actor_id,
        workspace_id: ws_id,
    };
    let ctx = nyd_core::plugins::ImportContext {
        store: &store,
        workspace_id: &ws_id.to_string(),
        default_project_id: None,
    };

    let mut cursor = std::io::Cursor::new(payload_bytes);
    let result = importer
        .import(&mut cursor, &ctx)
        .map_err(|e| ServerError::BadRequest(e.to_string()))?;

    Ok(Json(result))
}

pub async fn rest_export_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((ws_id, format)): Path<(Uuid, String)>,
) -> Result<axum::response::Response, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let registry = nyd_core::plugins::PluginRegistry::new();
    let exporter = registry
        .get_exporter(&format)
        .ok_or_else(|| ServerError::BadRequest(format!("Unsupported export format: {format}")))?;

    let store = ServerWorkspaceStore {
        store: &state.store,
        actor_id,
        workspace_id: ws_id,
    };
    let ctx = nyd_core::plugins::ExportContext {
        store: &store,
        workspace_id: &ws_id.to_string(),
        project_id: None,
        include_completed: true,
    };

    let mut buffer = Vec::new();
    exporter
        .export(&mut buffer, &ctx)
        .map_err(|e| ServerError::BadRequest(e.to_string()))?;

    let content_type = match format.as_str() {
        "json" | "todoist" => "application/json",
        _ => "application/octet-stream",
    };

    Ok(axum::response::Response::builder()
        .header(axum::http::header::CONTENT_TYPE, content_type)
        .body(axum::body::Body::from(buffer))
        .unwrap())
}

