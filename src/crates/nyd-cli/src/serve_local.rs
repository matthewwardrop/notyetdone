use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use nyd_sdk::{
    CreateProjectInput, CreateTaskInput, NydClient, ProjectView, SavedFilterView, TaskDeadlineView,
    TaskDueView, TaskFilter, TaskView, UpdateProjectInput, UpdateTaskInput,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use uuid::Uuid;

use crate::config::CliConfig;

#[derive(Clone)]
struct LocalServeState {
    client: Arc<NydClient>,
    config: CliConfig,
    workspace_id: String,
    db_path: String,
}

#[derive(Debug)]
struct LocalApiError(String);

impl IntoResponse for LocalApiError {
    fn into_response(self) -> Response {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": self.0 })),
        )
            .into_response()
    }
}

impl<E: std::fmt::Display> From<E> for LocalApiError {
    fn from(err: E) -> Self {
        Self(err.to_string())
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UiTaskDto {
    id: String,
    workspace_id: String,
    project_id: Option<String>,
    section_id: Option<String>,
    parent_task_id: Option<String>,
    title: String,
    description: String,
    status: String,
    is_completed: bool,
    priority: Option<i16>,
    sort_key: String,
    day_order: Option<i32>,
    is_collapsed: bool,
    start_date: Option<String>,
    due_date: Option<String>,
    due: Option<UiTaskDueDto>,
    deadline: Option<String>,
    completed_at: Option<String>,
    tags: Vec<String>,
    labels: Vec<String>,
    assignees: Vec<String>,
    url: Option<String>,
    created_at: String,
    updated_at: String,
    deleted: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UiTaskDueDto {
    date: String,
    datetime: Option<String>,
    timezone: Option<String>,
    string: Option<String>,
    lang: Option<String>,
    is_recurring: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UiProjectDto {
    id: String,
    workspace_id: String,
    raw_parent_id: Option<String>,
    effective_parent_id: Option<String>,
    has_cycle_conflict: bool,
    name: String,
    description: String,
    status: String,
    priority: Option<i16>,
    sort_key: String,
    tags: Vec<String>,
    deleted: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UiFilterDto {
    id: String,
    workspace_id: String,
    name: String,
    query: String,
    color: Option<String>,
    sort_key: String,
    is_favorite: bool,
    created_at: String,
    updated_at: String,
}

fn map_task_to_ui(t: TaskView) -> UiTaskDto {
    UiTaskDto {
        id: t.id,
        workspace_id: t.workspace_id,
        project_id: t.project_id,
        section_id: t.section_id,
        parent_task_id: t.parent_task_id,
        title: t.title,
        description: t.description,
        status: t.status,
        is_completed: t.is_completed,
        priority: t.priority,
        sort_key: t.sort_key,
        day_order: t.day_order,
        is_collapsed: t.is_collapsed,
        start_date: t.start_date,
        due_date: t.due_date,
        due: t.due.map(|d| UiTaskDueDto {
            date: d.date,
            datetime: d.datetime,
            timezone: d.timezone,
            string: d.string,
            lang: d.lang,
            is_recurring: d.is_recurring,
        }),
        deadline: t.deadline.map(|dl| dl.date),
        completed_at: t.completed_at,
        tags: t.tags,
        labels: t.labels,
        assignees: t.assignees,
        url: t.url,
        created_at: t.created_at,
        updated_at: t.updated_at,
        deleted: t.deleted,
    }
}

fn map_project_to_ui(p: ProjectView) -> UiProjectDto {
    UiProjectDto {
        id: p.id,
        workspace_id: p.workspace_id,
        raw_parent_id: p.raw_parent_id,
        effective_parent_id: p.effective_parent_id,
        has_cycle_conflict: p.has_cycle_conflict,
        name: p.name,
        description: p.description,
        status: p.status,
        priority: p.priority,
        sort_key: p.sort_key,
        tags: p.tags,
        deleted: p.deleted,
    }
}

fn map_filter_to_ui(f: SavedFilterView) -> UiFilterDto {
    UiFilterDto {
        id: f.id,
        workspace_id: f.workspace_id,
        name: f.name,
        query: f.query,
        color: f.color,
        sort_key: String::new(),
        is_favorite: false,
        created_at: f.created_at,
        updated_at: f.updated_at,
    }
}

async fn api_snapshot(State(state): State<LocalServeState>) -> Result<Json<serde_json::Value>, LocalApiError> {
    let ws_id = state.workspace_id.clone();
    let tasks = state.client.query_tasks(TaskFilter {
        workspace_id: ws_id.clone(),
        include_deleted: false,
        ..Default::default()
    })?;
    let projects = state.client.list_projects(ws_id.clone(), false)?;
    let filters = state.client.list_saved_filters(ws_id.clone())?;
    let last_seq = state.client.last_seen_workspace_seq(ws_id.clone()).unwrap_or(0);
    let dirty_count = state.client.dirty_document_count(ws_id.clone()).unwrap_or(0);

    let mut label_names = BTreeSet::new();
    for t in &tasks {
        for lbl in &t.labels {
            label_names.insert(lbl.clone());
        }
    }
    let labels_json: Vec<serde_json::Value> = label_names
        .into_iter()
        .map(|name| serde_json::json!({ "name": name, "color": null }))
        .collect();

    let ui_tasks: Vec<UiTaskDto> = tasks.into_iter().map(map_task_to_ui).collect();
    let ui_projects: Vec<UiProjectDto> = projects.into_iter().map(map_project_to_ui).collect();
    let ui_filters: Vec<UiFilterDto> = filters.into_iter().map(map_filter_to_ui).collect();

    let workspaces: Vec<serde_json::Value> = state
        .client
        .list_workspaces()
        .unwrap_or_default()
        .into_iter()
        .map(|id| serde_json::json!({ "id": id, "name": "Local CLI Replica" }))
        .collect();

    Ok(Json(serde_json::json!({
        "tasks": ui_tasks,
        "projects": ui_projects,
        "labels": labels_json,
        "filters": ui_filters,
        "workspaces": workspaces,
        "info": {
            "workspaceId": ws_id,
            "lastSeenSeq": last_seq,
            "dirtyCount": dirty_count,
            "dbPath": state.db_path,
        }
    })))
}

async fn api_sync(State(state): State<LocalServeState>) -> Result<Json<serde_json::Value>, LocalApiError> {
    let server_url = state
        .config
        .server_url
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| LocalApiError("No remote server configured. Run `nyd auth login` first.".into()))?;
    let token = state.config.token.as_deref();
    let ws_uuid = Uuid::parse_str(&state.workspace_id)?;

    let res = crate::sync::run_sync(&state.client, server_url, token, ws_uuid).await?;
    let last_seq = state
        .client
        .last_seen_workspace_seq(state.workspace_id.clone())
        .unwrap_or(res.last_seen_workspace_seq);

    Ok(Json(serde_json::json!({
        "lastSeenSeq": last_seq,
        "framesSent": res.frames_sent,
        "framesReceived": res.frames_received,
    })))
}

#[derive(Deserialize)]
struct TaskQueryParams {
    filter: Option<String>,
}

async fn api_list_tasks(
    State(state): State<LocalServeState>,
    Query(q): Query<TaskQueryParams>,
) -> Result<Json<Vec<UiTaskDto>>, LocalApiError> {
    let ws_id = state.workspace_id.clone();
    let tasks = if let Some(filter) = q.filter.filter(|f| !f.trim().is_empty()) {
        state.client.filter_tasks(ws_id, filter)?
    } else {
        state.client.query_tasks(TaskFilter {
            workspace_id: ws_id,
            include_deleted: false,
            ..Default::default()
        })?
    };
    Ok(Json(tasks.into_iter().map(map_task_to_ui).collect()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateTaskBody {
    title: String,
    description: Option<String>,
    priority: Option<i16>,
    project_id: Option<String>,
    parent_task_id: Option<String>,
    due_date: Option<String>,
    deadline: Option<String>,
    labels: Option<Vec<String>>,
}

async fn api_create_task(
    State(state): State<LocalServeState>,
    Json(body): Json<CreateTaskBody>,
) -> Result<Json<UiTaskDto>, LocalApiError> {
    let created = state.client.create_task(CreateTaskInput {
        workspace_id: state.workspace_id.clone(),
        project_id: body.project_id.filter(|s| !s.trim().is_empty()),
        section_id: None,
        parent_task_id: body.parent_task_id.filter(|s| !s.trim().is_empty()),
        title: body.title,
        description: body.description.unwrap_or_default(),
        priority: body.priority,
        due_date: body.due_date.clone().filter(|s| !s.trim().is_empty()),
        due: body.due_date.filter(|s| !s.trim().is_empty()).map(|d| TaskDueView {
            date: d,
            datetime: None,
            timezone: None,
            string: None,
            lang: None,
            is_recurring: false,
        }),
        deadline: body
            .deadline
            .filter(|s| !s.trim().is_empty())
            .map(|d| TaskDeadlineView { date: d, lang: None }),
        duration: None,
        labels: body.labels.unwrap_or_default(),
        assignee_id: None,
        foreign_sync_ids: HashMap::new(),
        url: None,
        created_at: None,
        updated_at: None,
    })?;
    Ok(Json(map_task_to_ui(created)))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PatchTaskBody {
    title: Option<String>,
    description: Option<String>,
    status: Option<String>,
    is_completed: Option<bool>,
    priority: Option<i16>,
    sort_key: Option<String>,
    due_date: Option<String>,
    due_datetime: Option<String>,
    due_timezone: Option<String>,
    due_string: Option<String>,
    is_recurring: Option<bool>,
    deadline: Option<String>,
    project_id: Option<String>,
    clear_project: Option<bool>,
    add_labels: Option<Vec<String>>,
    remove_labels: Option<Vec<String>>,
}

async fn api_patch_task(
    State(state): State<LocalServeState>,
    Path(task_id): Path<String>,
    Json(body): Json<PatchTaskBody>,
) -> Result<Json<UiTaskDto>, LocalApiError> {
    let due_view = if let Some(ref due_d) = body.due_date {
        if due_d.trim().is_empty() {
            None
        } else {
            let existing = state
                .client
                .get_task(state.workspace_id.clone(), task_id.clone())
                .ok();
            let base_due = existing.and_then(|t| t.due);
            let is_recurring = body
                .is_recurring
                .unwrap_or_else(|| base_due.as_ref().map(|d| d.is_recurring).unwrap_or(false));
            let string = if is_recurring {
                body.due_string
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| base_due.as_ref().and_then(|d| d.string.clone()))
            } else {
                None
            };
            let datetime = match &body.due_datetime {
                Some(dt) if dt.trim().is_empty() => None,
                Some(dt) => Some(dt.trim().to_string()),
                None => base_due.as_ref().and_then(|d| d.datetime.clone()),
            };
            let timezone = match &body.due_timezone {
                Some(tz) if tz.trim().is_empty() => None,
                Some(tz) => Some(tz.trim().to_string()),
                None => base_due.as_ref().and_then(|d| d.timezone.clone()),
            };
            Some(TaskDueView {
                date: due_d.clone(),
                datetime,
                timezone,
                string,
                lang: Some("en".into()),
                is_recurring,
            })
        }
    } else if body.due_string.is_some()
        || body.is_recurring.is_some()
        || body.due_datetime.is_some()
        || body.due_timezone.is_some()
    {
        let existing = state
            .client
            .get_task(state.workspace_id.clone(), task_id.clone())
            .ok();
        let base_due = existing.and_then(|t| t.due);
        let is_recurring = body
            .is_recurring
            .unwrap_or_else(|| base_due.as_ref().map(|d| d.is_recurring).unwrap_or(false));
        let string = if is_recurring {
            body.due_string
                .clone()
                .filter(|s| !s.trim().is_empty())
                .or_else(|| base_due.as_ref().and_then(|d| d.string.clone()))
        } else {
            None
        };
        let date = base_due
            .as_ref()
            .map(|d| d.date.clone())
            .unwrap_or_else(|| chrono::Utc::now().format("%Y-%m-%d").to_string());
        let datetime = match &body.due_datetime {
            Some(dt) if dt.trim().is_empty() => None,
            Some(dt) => Some(dt.trim().to_string()),
            None => base_due.as_ref().and_then(|d| d.datetime.clone()),
        };
        let timezone = match &body.due_timezone {
            Some(tz) if tz.trim().is_empty() => None,
            Some(tz) => Some(tz.trim().to_string()),
            None => base_due.as_ref().and_then(|d| d.timezone.clone()),
        };
        Some(TaskDueView {
            date,
            datetime,
            timezone,
            string,
            lang: Some("en".into()),
            is_recurring,
        })
    } else {
        None
    };

    let updated = state.client.update_task(UpdateTaskInput {
        workspace_id: state.workspace_id.clone(),
        task_id,
        title: body.title,
        description: body.description,
        project_id: body.project_id,
        clear_project: body.clear_project.unwrap_or(false),
        section_id: None,
        clear_section: false,
        status: body.status,
        is_completed: body.is_completed,
        priority: body.priority,
        day_order: None,
        is_collapsed: None,
        assignee_id: None,
        assigner_id: None,
        sort_key: body.sort_key,
        due_date: body.due_date,
        due: due_view,
        deadline: body
            .deadline
            .map(|d| TaskDeadlineView { date: d, lang: None }),
        duration: None,
        foreign_sync_ids: HashMap::new(),
        url: None,
        created_at: None,
        updated_at: None,
        add_tags: Vec::new(),
        remove_tags: Vec::new(),
        add_labels: body.add_labels.unwrap_or_default(),
        remove_labels: body.remove_labels.unwrap_or_default(),
        add_assignees: Vec::new(),
        remove_assignees: Vec::new(),
    })?;
    Ok(Json(map_task_to_ui(updated)))
}

async fn api_delete_task(
    State(state): State<LocalServeState>,
    Path(task_id): Path<String>,
) -> Result<StatusCode, LocalApiError> {
    state
        .client
        .delete_task(state.workspace_id.clone(), task_id, None)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateProjectBody {
    name: String,
    description: Option<String>,
    parent_project_id: Option<String>,
}

async fn api_create_project(
    State(state): State<LocalServeState>,
    Json(body): Json<CreateProjectBody>,
) -> Result<Json<UiProjectDto>, LocalApiError> {
    let created = state.client.create_project(CreateProjectInput {
        workspace_id: state.workspace_id.clone(),
        name: body.name,
        description: body.description.unwrap_or_default(),
        parent_project_id: body.parent_project_id.filter(|s| !s.trim().is_empty()),
        foreign_sync_ids: HashMap::new(),
        created_at: None,
        updated_at: None,
    })?;
    Ok(Json(map_project_to_ui(created)))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PatchProjectBody {
    name: Option<String>,
    description: Option<String>,
    parent_project_id: Option<String>,
    clear_parent_project: Option<bool>,
    sort_key: Option<String>,
}

async fn api_patch_project(
    State(state): State<LocalServeState>,
    Path(project_id): Path<String>,
    Json(body): Json<PatchProjectBody>,
) -> Result<Json<UiProjectDto>, LocalApiError> {
    let updated = state.client.update_project(UpdateProjectInput {
        workspace_id: state.workspace_id.clone(),
        project_id,
        name: body.name,
        description: body.description,
        parent_project_id: body.parent_project_id,
        clear_parent_project: body.clear_parent_project.unwrap_or(false),
        status: None,
        priority: None,
        sort_key: body.sort_key,
        foreign_sync_ids: HashMap::new(),
        created_at: None,
        updated_at: None,
    })?;
    Ok(Json(map_project_to_ui(updated)))
}

async fn api_delete_project(
    State(state): State<LocalServeState>,
    Path(project_id): Path<String>,
) -> Result<StatusCode, LocalApiError> {
    state
        .client
        .delete_project(state.workspace_id.clone(), project_id, None)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn api_list_filters(
    State(state): State<LocalServeState>,
) -> Result<Json<Vec<UiFilterDto>>, LocalApiError> {
    let filters = state
        .client
        .list_saved_filters(state.workspace_id.clone())?;
    Ok(Json(filters.into_iter().map(map_filter_to_ui).collect()))
}

#[derive(Deserialize)]
struct SaveFilterBody {
    name: String,
    query: String,
    color: Option<String>,
}

async fn api_create_filter(
    State(state): State<LocalServeState>,
    Json(body): Json<SaveFilterBody>,
) -> Result<Json<UiFilterDto>, LocalApiError> {
    let created = state.client.create_saved_filter(
        state.workspace_id.clone(),
        body.name,
        body.query,
        body.color,
    )?;
    Ok(Json(map_filter_to_ui(created)))
}

async fn api_patch_filter(
    State(state): State<LocalServeState>,
    Path(filter_id): Path<String>,
    Json(body): Json<SaveFilterBody>,
) -> Result<Json<UiFilterDto>, LocalApiError> {
    let updated = state.client.update_saved_filter(
        state.workspace_id.clone(),
        filter_id,
        Some(body.name),
        Some(body.query),
        body.color,
    )?;
    Ok(Json(map_filter_to_ui(updated)))
}

async fn api_delete_filter(
    State(state): State<LocalServeState>,
    Path(filter_id): Path<String>,
) -> Result<StatusCode, LocalApiError> {
    state
        .client
        .delete_saved_filter(state.workspace_id.clone(), filter_id)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FilterCountsBody {
    queries: Vec<String>,
}

async fn api_filter_counts(
    State(state): State<LocalServeState>,
    Json(body): Json<FilterCountsBody>,
) -> Result<Json<serde_json::Value>, LocalApiError> {
    let counts = state
        .client
        .count_filters(state.workspace_id.clone(), body.queries)?;
    Ok(Json(serde_json::json!({ "counts": counts })))
}

pub async fn run_local_serve(
    args: &[String],
    config: &CliConfig,
    db_path: &std::path::Path,
    workspace_id: &str,
    client: NydClient,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut bind_addr_str = std::env::var("NYD_BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:4000".to_string());

    for i in 0..args.len() {
        if args[i] == "--bind" && i + 1 < args.len() {
            bind_addr_str = args[i + 1].clone();
        } else if let Some(rest) = args[i].strip_prefix("--bind=") {
            bind_addr_str = rest.to_string();
        }
    }

    let addr: std::net::SocketAddr = bind_addr_str.parse()?;
    let state = LocalServeState {
        client: Arc::new(client),
        config: config.clone(),
        workspace_id: workspace_id.to_string(),
        db_path: db_path.to_string_lossy().to_string(),
    };

    let mut router = Router::new()
        .route("/api/snapshot", get(api_snapshot))
        .route("/api/sync", post(api_sync))
        .route("/api/tasks", get(api_list_tasks).post(api_create_task))
        .route(
            "/api/tasks/:id",
            patch(api_patch_task).delete(api_delete_task),
        )
        .route("/api/projects", post(api_create_project))
        .route(
            "/api/projects/:id",
            patch(api_patch_project).delete(api_delete_project),
        )
        .route("/api/filters", get(api_list_filters).post(api_create_filter))
        .route(
            "/api/filters/:id",
            patch(api_patch_filter).delete(api_delete_filter),
        )
        .route("/api/filter-counts", post(api_filter_counts))
        .with_state(state);

    #[cfg(feature = "bundle-ui")]
    let serve_ui = !args.iter().any(|a| a == "--no-ui")
        && std::env::var("NYD_SERVE_UI")
            .map(|v| v != "0" && !v.eq_ignore_ascii_case("false"))
            .unwrap_or(true);

    #[cfg(feature = "bundle-ui")]
    if serve_ui {
        router = router
            .route("/", get(nyd_server::ui::bundled_index_handler))
            .fallback(nyd_server::ui::bundled_fallback_handler);
    }

    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!(
        "\x1b[1;32mNotYetDone Local CLI UI\x1b[0m listening on http://{addr} (db: {}, workspace: {workspace_id})",
        db_path.display()
    );
    axum::serve(listener, router).await?;
    Ok(())
}
