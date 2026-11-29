pub mod db;
pub mod error;
pub mod graphql;
pub mod rest;
pub mod router;
pub mod store;
pub mod types;
pub mod ui;
pub mod ws;

use std::sync::Arc;

pub use error::ServerError;
pub use graphql::{
    GqlCreateTaskInput, GqlMeMutation, GqlPageInfo, GqlProject, GqlProjectConnection,
    GqlProjectEdge, GqlRegisterUserInput, GqlTask, GqlTaskConnection, GqlTaskDeadline, GqlTaskDue,
    GqlTaskDuration, GqlTaskEdge, GqlUpdateProjectInput, GqlUpdateTaskInput, GqlWorkspace,
    GqlWorkspaceConnection, GqlWorkspaceEdge, GqlWorkspaceMember, GqlWorkspaceMutation,
    GraphQlLoaders, LoaderStats, MutationRoot, NydGraphQLSchema, QueryRoot, SubscriptionRoot, TaskDbGraphQLSchema,
};
pub use nyd_core::{
    extract_primary_foreign_id, fractional_index_between, resolve_project_hierarchy, EntityType,
    ProjectDocument, ProjectHierarchyNode, ProjectStatus, ProjectView, TaskDeadlineView,
    TaskDocument, TaskDueView, TaskDurationView, TaskView,
};
pub use nyd_core::{DirtyDocRef, PeerSyncSession, SyncWireMessage};
pub use rest::{
    RestAddOrInviteMemberBody, RestAdminCreateTokenBody, RestAdminCreateUserBody,
    RestAdminSetPasswordBody, RestAdminUpdateUserBody, RestChangePasswordBody,
    RestCreateTaskBody, RestCreateTokenBody, RestCreateWorkspaceBody, RestLoginBody,
    RestMeResponse, RestPatchTaskBody, RestRegisterUserBody, RestUpdateMemberRoleBody,
    RestUpdateServerConfigBody, RestWorkspaceView, AuthStatusResponse,
};
pub use router::{build_router, AppState};
pub use store::{ServerStore, ServerWorkspaceStore};
pub use types::{
    AdminCreateUserInput, AdminUpdateUserInput, AdminUserView, ApiTokenView, CreatedApiToken,
    GqlLabel, GqlWorkspaceEvent, MeView, RegisteredUserResponse, ServerConfigView, UserView,
    WorkspaceMemberDetailView, WorkspaceMemberRecord, WorkspaceRole,
};

pub fn resolve_db_path(args: &[String]) -> String {
    for i in 0..args.len() {
        if args[i] == "--db" && i + 1 < args.len() {
            return args[i + 1].clone();
        }
        if let Some(rest) = args[i].strip_prefix("--db=") {
            return rest.to_string();
        }
    }
    if let Ok(p) = std::env::var("DATABASE_URL") {
        return p;
    }
    if let Ok(p) = std::env::var("NYD_DB_PATH") {
        return p;
    }
    if std::path::Path::new("nyd.db").exists() {
        return "nyd.db".to_string();
    }
    "nyd.db".to_string()
}

pub async fn run_server(args: &[String], db_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let enable_graphiql = args
        .iter()
        .any(|a| a == "--enable-graphiql" || a == "--graphiql")
        || std::env::var("NYD_ENABLE_GRAPHIQL")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

    if args
        .iter()
        .any(|a| a == "--disable-registration" || a == "--no-registration")
    {
        std::env::set_var("TASKDB_ALLOW_REGISTRATION", "false");
        std::env::set_var("NYD_ALLOW_REGISTRATION", "false");
    }

    let store = Arc::new(ServerStore::open(db_path)?);

    #[cfg(feature = "bundle-ui")]
    let serve_ui = !args.iter().any(|a| a == "--no-ui")
        && std::env::var("NYD_SERVE_UI")
            .or_else(|_| std::env::var("TASKDB_SERVE_UI"))
            .map(|v| v != "0" && !v.eq_ignore_ascii_case("false"))
            .unwrap_or(true);

    #[cfg(feature = "bundle-ui")]
    let app_state = AppState::with_options(store, enable_graphiql, serve_ui);
    #[cfg(not(feature = "bundle-ui"))]
    let app_state = AppState::with_graphiql(store, enable_graphiql);

    let router = build_router(app_state);

    let mut bind_addr_str = std::env::var("NYD_BIND_ADDR")
        .or_else(|_| std::env::var("TASKDB_BIND_ADDR"))
        .unwrap_or_else(|_| "0.0.0.0:4000".to_string());

    for i in 0..args.len() {
        if (args[i] == "--bind" || args[i] == "-b") && i + 1 < args.len() {
            bind_addr_str = args[i + 1].clone();
        } else if let Some(rest) = args[i].strip_prefix("--bind=") {
            bind_addr_str = rest.to_string();
        } else if (args[i] == "--port" || args[i] == "-p") && i + 1 < args.len() {
            bind_addr_str = format!("0.0.0.0:{}", args[i + 1]);
        } else if let Some(rest) = args[i].strip_prefix("--port=") {
            bind_addr_str = format!("0.0.0.0:{}", rest);
        }
    }

    let addr: std::net::SocketAddr = bind_addr_str.parse()?;

    #[cfg(feature = "bundle-ui")]
    let ui_info = if serve_ui { ", ui: bundled" } else { ", ui: disabled" };
    #[cfg(not(feature = "bundle-ui"))]
    let ui_info = "";

    println!(
        "\x1b[1;32mNotYetDone Server (nyd)\x1b[0m listening on http://{addr} (db: {db_path}, graphiql: {enable_graphiql}{ui_info})"
    );
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router).await?;
    Ok(())
}

