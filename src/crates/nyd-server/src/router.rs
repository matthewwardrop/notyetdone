use std::sync::Arc;

use async_graphql::Schema;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse},
    routing::{delete, get, patch, post},
    Json, Router,
};

use crate::graphql::{MutationRoot, NydGraphQLSchema, QueryRoot, SubscriptionRoot};
use crate::rest::{
    extract_actor_id, rest_add_or_invite_workspace_member, rest_admin_create_user,
    rest_admin_create_user_token, rest_admin_delete_user, rest_admin_get_config,
    rest_admin_list_users, rest_admin_set_user_password, rest_admin_update_config,
    rest_admin_update_user, rest_auth_status, rest_change_my_password, rest_create_filter,
    rest_create_my_token, rest_create_task, rest_create_workspace, rest_delete_filter,
    rest_delete_project, rest_delete_task, rest_export_workspace, rest_get_me,
    rest_import_workspace, rest_list_filters, rest_list_my_tokens, rest_list_projects,
    rest_list_tasks, rest_list_workspace_members, rest_list_workspaces, rest_login,
    rest_patch_filter, rest_patch_task, rest_register_user, rest_remove_workspace_member,
    rest_restore_task, rest_update_workspace_member_role, RestLoginBody,
};
use crate::store::ServerStore;
#[cfg(feature = "bundle-ui")]
use crate::ui;
use crate::ws::{graphql_handler, graphql_ws_handler, ws_sync_handler};

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<ServerStore>,
    pub graphql_schema: NydGraphQLSchema,
    pub enable_graphiql: bool,
    #[cfg(feature = "bundle-ui")]
    pub serve_ui: bool,
}

impl AppState {
    pub fn new(store: Arc<ServerStore>) -> Self {
        Self::with_graphiql(store, false)
    }

    pub fn with_graphiql(store: Arc<ServerStore>, enable_graphiql: bool) -> Self {
        #[cfg(feature = "bundle-ui")]
        return Self::with_options(store, enable_graphiql, true);

        #[cfg(not(feature = "bundle-ui"))]
        {
            let mut state = Self {
                store: store.clone(),
                graphql_schema: Schema::build(QueryRoot, MutationRoot, SubscriptionRoot).finish(),
                enable_graphiql,
            };
            state.graphql_schema = Schema::build(QueryRoot, MutationRoot, SubscriptionRoot)
                .data(state.clone())
                .finish();
            state
        }
    }

    #[cfg(feature = "bundle-ui")]
    pub fn with_options(store: Arc<ServerStore>, enable_graphiql: bool, serve_ui: bool) -> Self {
        let mut state = Self {
            store: store.clone(),
            graphql_schema: Schema::build(QueryRoot, MutationRoot, SubscriptionRoot).finish(),
            enable_graphiql,
            serve_ui,
        };
        state.graphql_schema = Schema::build(QueryRoot, MutationRoot, SubscriptionRoot)
            .data(state.clone())
            .finish();
        state
    }
}

pub fn build_router(state: AppState) -> Router {
    let mut router = Router::new();

    #[cfg(not(feature = "bundle-ui"))]
    {
        router = router.route("/", get(graphiql_handler).post(graphql_handler));
    }

    #[cfg(feature = "bundle-ui")]
    {
        if state.serve_ui {
            router = router.route(
                "/",
                get(ui::bundled_index_handler).post(rest_root_post_handler),
            );
        } else {
            router = router.route("/", get(graphiql_handler).post(graphql_handler));
        }
    }

    router = router
        .route("/graphiql", get(graphiql_handler))
        .route("/health", get(health_handler))
        .route("/v1/auth/status", get(rest_auth_status).post(rest_auth_status))
        .route("/auth/status", get(rest_auth_status).post(rest_auth_status))
        .route("/v1/auth/login", post(rest_login).get(serve_spa_or_redirect))
        .route("/v1/auth/signin", post(rest_login).get(serve_spa_or_redirect))
        .route("/auth/login", post(rest_login).get(serve_spa_or_redirect))
        .route("/auth/signin", post(rest_login).get(serve_spa_or_redirect))
        .route("/login", post(rest_login).get(serve_spa_or_redirect))
        .route("/signin", post(rest_login).get(serve_spa_or_redirect))
        .route("/v1/auth/signup", post(rest_register_user).get(serve_spa_or_redirect))
        .route("/v1/auth/register", post(rest_register_user).get(serve_spa_or_redirect))
        .route("/auth/signup", post(rest_register_user).get(serve_spa_or_redirect))
        .route("/auth/register", post(rest_register_user).get(serve_spa_or_redirect))
        .route("/signup", post(rest_register_user).get(serve_spa_or_redirect))
        .route("/register", post(rest_register_user).get(serve_spa_or_redirect))
        .route("/v1/users", post(rest_register_user).get(serve_spa_or_redirect))
        .route("/v1/admin/users", get(rest_admin_list_users).post(rest_admin_create_user))
        .route("/v1/admin/users/:user_id", patch(rest_admin_update_user).delete(rest_admin_delete_user))
        .route("/v1/admin/users/:user_id/password", post(rest_admin_set_user_password))
        .route("/v1/admin/users/:user_id/tokens", post(rest_admin_create_user_token))
        .route(
            "/v1/admin/config",
            get(rest_admin_get_config)
                .patch(rest_admin_update_config)
                .post(rest_admin_update_config),
        )
        .route("/v1/me", get(rest_get_me))
        .route("/v1/me/password", post(rest_change_my_password).patch(rest_change_my_password))
        .route(
            "/v1/me/tokens",
            get(rest_list_my_tokens).post(rest_create_my_token),
        )
        .route(
            "/v1/workspaces",
            get(rest_list_workspaces).post(rest_create_workspace),
        )
        .route(
            "/v1/workspaces/:ws_id/members",
            get(rest_list_workspace_members).post(rest_add_or_invite_workspace_member),
        )
        .route(
            "/v1/workspaces/:ws_id/members/:target_user_id",
            patch(rest_update_workspace_member_role).delete(rest_remove_workspace_member),
        )
        .route("/v1/workspaces/:ws_id/tasks", get(rest_list_tasks).post(rest_create_task))
        .route("/v1/workspaces/:ws_id/tasks/:task_id", patch(rest_patch_task).delete(rest_delete_task))
        .route("/v1/workspaces/:ws_id/tasks/:task_id/restore", post(rest_restore_task))
        .route("/v1/workspaces/:ws_id/projects", get(rest_list_projects))
        .route("/v1/workspaces/:ws_id/projects/:project_id", delete(rest_delete_project))
        .route("/v1/workspaces/:ws_id/filters", get(rest_list_filters).post(rest_create_filter))
        .route("/v1/workspaces/:ws_id/filters/:filter_id", patch(rest_patch_filter).delete(rest_delete_filter))
        .route("/v1/workspaces/:ws_id/import/:format", post(rest_import_workspace))
        .route("/v1/workspaces/:ws_id/export/:format", get(rest_export_workspace))
        .route("/v1/graphql", get(graphiql_handler).post(graphql_handler))
        .route("/v1/graphql/ws", get(graphql_ws_handler))
        .route("/v1/ws/sync", get(ws_sync_handler));

    #[cfg(feature = "bundle-ui")]
    {
        if state.serve_ui {
            router = router.fallback(ui::bundled_fallback_handler);
        }
    }

    router
        .layer(axum::middleware::from_fn(cors_middleware))
        .with_state(state)
}

pub async fn serve_spa_or_redirect(
    State(state): State<AppState>,
    req: axum::extract::Request,
) -> axum::response::Response {
    let path = req.uri().path();
    let wants_json = req
        .headers()
        .get("accept")
        .and_then(|a| a.to_str().ok())
        .map(|a| a.contains("application/json") && !a.contains("text/html"))
        .unwrap_or(false);

    if path.starts_with("/v1/") || wants_json {
        return (
            StatusCode::METHOD_NOT_ALLOWED,
            Json(serde_json::json!({
                "error": "Method Not Allowed. Use POST for authentication."
            })),
        )
            .into_response();
    }

    #[cfg(feature = "bundle-ui")]
    {
        if state.serve_ui {
            return ui::bundled_index_handler(req).await;
        }
    }
    let _ = state;
    let _ = req;
    axum::response::Redirect::temporary("/").into_response()
}

#[allow(dead_code)]
pub async fn rest_root_post_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> axum::response::Response {
    let mut login_body_opt = serde_json::from_slice::<RestLoginBody>(&body).ok();
    if login_body_opt.is_none() {
        if let Ok(form_str) = std::str::from_utf8(&body) {
            let mut uname = None;
            let mut pwd = None;
            let mut tok = None;
            for pair in form_str.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    let decoded = v.replace('+', " ");
                    if k == "username" {
                        uname = Some(decoded);
                    } else if k == "password" {
                        pwd = Some(decoded);
                    } else if k == "token" {
                        tok = Some(decoded);
                    }
                }
            }
            if uname.is_some() || tok.is_some() {
                login_body_opt = Some(RestLoginBody {
                    username: uname,
                    password: pwd,
                    token: tok,
                    token_name: Some("web-session".into()),
                });
            }
        }
    }
    if let Some(login_body) = login_body_opt {
        if login_body.username.is_some() || login_body.token.is_some() {
            match rest_login(State(state), Json(login_body)).await {
                Ok(resp) => return resp.into_response(),
                Err(err) => return err.into_response(),
            }
        }
    }
    if let Ok(gql_req) = serde_json::from_slice::<async_graphql::Request>(&body) {
        let actor_id = extract_actor_id(&state.store, &headers).ok();
        let mut req = gql_req;
        if let Some(uid) = actor_id {
            req = req.data(uid);
        }
        let res = state.graphql_schema.execute(req).await;
        return Json(res).into_response();
    }
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({
            "error": "Invalid request. For authentication use POST /v1/auth/login with JSON body."
        })),
    )
        .into_response()
}

pub async fn cors_middleware(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    if req.method() == axum::http::Method::OPTIONS {
        let mut resp = StatusCode::NO_CONTENT.into_response();
        insert_cors_headers(resp.headers_mut());
        return resp;
    }
    let mut resp = next.run(req).await;
    insert_cors_headers(resp.headers_mut());
    resp
}

pub fn insert_cors_headers(headers: &mut HeaderMap) {
    use axum::http::HeaderValue;
    headers.insert("access-control-allow-origin", HeaderValue::from_static("*"));
    headers.insert(
        "access-control-allow-methods",
        HeaderValue::from_static("GET, POST, PATCH, PUT, DELETE, OPTIONS"),
    );
    headers.insert(
        "access-control-allow-headers",
        HeaderValue::from_static("content-type, authorization, x-api-key, x-user-id"),
    );
}

const GRAPHIQL_V5_HTML: &str = r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>GraphiQL 5</title>
    <style>
      body {
        margin: 0;
      }

      #graphiql {
        height: 100dvh;
      }

      .loading {
        height: 100%;
        display: flex;
        align-items: center;
        justify-content: center;
        font-family: system-ui, sans-serif;
        font-size: 1.5rem;
      }
    </style>
    <link
      rel="stylesheet"
      href="https://esm.sh/graphiql@5.4.0/dist/style.css"
      crossorigin="anonymous"
    />
    <link
      rel="stylesheet"
      href="https://esm.sh/@graphiql/plugin-explorer@5.1.5/dist/style.css"
      crossorigin="anonymous"
    />
    <script type="importmap">
      {
        "imports": {
          "react": "https://esm.sh/react@19.1.0",
          "react/": "https://esm.sh/react@19.1.0/",
          "react-dom": "https://esm.sh/react-dom@19.1.0",
          "react-dom/": "https://esm.sh/react-dom@19.1.0/",
          "graphiql": "https://esm.sh/graphiql@5.4.0?standalone&external=react,react-dom,@graphiql/react,graphql",
          "graphiql/": "https://esm.sh/graphiql@5.4.0/",
          "@graphiql/plugin-explorer": "https://esm.sh/@graphiql/plugin-explorer@5.1.5?standalone&external=react,@graphiql/react,graphql",
          "@graphiql/react": "https://esm.sh/@graphiql/react@0.39.0?standalone&external=react,react-dom,graphql,@graphiql/toolkit,@emotion/is-prop-valid",
          "@graphiql/toolkit": "https://esm.sh/@graphiql/toolkit@0.12.1?standalone&external=graphql",
          "graphql": "https://esm.sh/graphql@16.11.0",
          "@emotion/is-prop-valid": "data:text/javascript,"
        }
      }
    </script>
    <script type="module">
      import React from 'react';
      import ReactDOM from 'react-dom/client';
      import { GraphiQL, HISTORY_PLUGIN } from 'graphiql';
      import { createGraphiQLFetcher } from '@graphiql/toolkit';
      import { explorerPlugin } from '@graphiql/plugin-explorer';
      import 'graphiql/setup-workers/esm.sh';

      const fetcher = createGraphiQLFetcher({
        url: new URL('/v1/graphql', window.location.origin).toString(),
      });
      const plugins = [HISTORY_PLUGIN, explorerPlugin()];

      function App() {
        return React.createElement(GraphiQL, {
          fetcher,
          plugins,
          defaultEditorToolsVisibility: true,
        });
      }

      const container = document.getElementById('graphiql');
      const root = ReactDOM.createRoot(container);
      root.render(React.createElement(App));
    </script>
  </head>
  <body>
    <div id="graphiql">
      <div class="loading">Loading GraphiQL 5…</div>
    </div>
  </body>
</html>
"#;

pub async fn graphiql_handler(State(state): State<AppState>) -> impl IntoResponse {
    if state.enable_graphiql {
        Html(GRAPHIQL_V5_HTML).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "GraphiQL is disabled. Start server with --enable-graphiql or NYD_ENABLE_GRAPHIQL=1 (or TASKDB_ENABLE_GRAPHIQL=1)"
            })),
        )
            .into_response()
    }
}

pub async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
    }))
}

