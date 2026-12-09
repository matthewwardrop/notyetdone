use async_graphql::{Context, InputObject, Object, SimpleObject};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ServerError;
use crate::graphql::pagination::paginate_workspaces;
use crate::graphql::{GqlWorkspace, GqlWorkspaceConnection, GraphQlLoaders};
use crate::router::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, async_graphql::Enum)]
#[graphql(rename_items = "camelCase")]
pub enum WorkspaceRole {
    Owner,
    Admin,
    Editor,
    Viewer,
}

impl WorkspaceRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            WorkspaceRole::Owner => "Owner",
            WorkspaceRole::Admin => "Admin",
            WorkspaceRole::Editor => "Editor",
            WorkspaceRole::Viewer => "Viewer",
        }
    }

    pub fn parse(s: &str) -> Result<Self, ServerError> {
        match s.to_ascii_lowercase().as_str() {
            "owner" => Ok(WorkspaceRole::Owner),
            "admin" => Ok(WorkspaceRole::Admin),
            "editor" => Ok(WorkspaceRole::Editor),
            "viewer" => Ok(WorkspaceRole::Viewer),
            _ => Err(ServerError::BadRequest(format!("invalid role: {s}"))),
        }
    }

    pub fn can_read(&self) -> bool {
        true
    }

    pub fn can_edit(&self) -> bool {
        matches!(
            self,
            WorkspaceRole::Owner | WorkspaceRole::Admin | WorkspaceRole::Editor
        )
    }

    pub fn can_manage_members(&self) -> bool {
        matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin)
    }
}

/// Public representation of a user visible to workspace teammates.
/// Never exposes private account data (`apiTokens`, `email`, `workspaces`, `defaultWorkspace`, `createdAt`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserView {
    pub id: String,
    pub username: String,
    pub display_name: String,
}

#[Object(name = "User")]
impl UserView {
    async fn id(&self) -> &str {
        &self.id
    }

    async fn username(&self) -> &str {
        &self.username
    }

    async fn display_name(&self) -> &str {
        &self.display_name
    }
}

fn default_true() -> bool {
    true
}

/// Authenticated user's own profile (`me`), including private fields (`email`, `apiTokens`, `workspaces`, `defaultWorkspace`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeView {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub email: Option<String>,
    pub default_workspace_id: String,
    pub created_at: String,
    #[serde(default)]
    pub is_admin: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[Object(name = "Me")]
impl MeView {
    async fn id(&self) -> &str {
        &self.id
    }

    async fn username(&self) -> &str {
        &self.username
    }

    async fn display_name(&self) -> &str {
        &self.display_name
    }

    async fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    async fn is_admin(&self) -> bool {
        self.is_admin
    }

    async fn is_active(&self) -> bool {
        self.is_active
    }

    async fn default_workspace(
        &self,
        ctx: &Context<'_>,
    ) -> async_graphql::Result<Option<GqlWorkspace>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let uid = Uuid::parse_str(&self.id)?;
        if uid != actor_id {
            return Err(async_graphql::Error::new("forbidden"));
        }
        let ws_id = Uuid::parse_str(&self.default_workspace_id)?;
        let ws = loaders
            .workspaces
            .load_one(ws_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?;
        Ok(ws.map(|w| GqlWorkspace {
            id: w.id.to_string(),
            name: w.name,
        }))
    }

    async fn workspaces(
        &self,
        ctx: &Context<'_>,
        first: Option<usize>,
        after: Option<String>,
        offset: Option<usize>,
    ) -> async_graphql::Result<GqlWorkspaceConnection> {
        let state = ctx.data::<AppState>()?;
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let uid = Uuid::parse_str(&self.id)?;
        if uid != actor_id {
            return Err(async_graphql::Error::new("forbidden"));
        }
        let list = state.store.list_workspaces(actor_id)?;
        loaders.prime_workspaces(&list).await;
        let items: Vec<GqlWorkspace> = list
            .into_iter()
            .map(|w| GqlWorkspace {
                id: w.id.to_string(),
                name: w.name,
            })
            .collect();
        Ok(paginate_workspaces(items, first, after, offset))
    }

    async fn api_tokens(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<ApiTokenView>> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let uid = Uuid::parse_str(&self.id)?;
        if uid != actor_id {
            return Err(async_graphql::Error::new("forbidden"));
        }
        Ok(state.store.list_api_tokens(actor_id)?)
    }

    async fn created_at(&self) -> &str {
        &self.created_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct ApiTokenView {
    pub token_prefix: String,
    pub name: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct CreatedApiToken {
    /// Full secret bearer token (`tdb_...`). Only returned once at creation time!
    pub api_token: String,
    pub token_prefix: String,
    pub name: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct RegisteredUserResponse {
    pub user: MeView,
    pub default_workspace: GqlWorkspace,
    /// Full secret bearer token (`tdb_...`) for authenticating via `Authorization: Bearer <token>`.
    pub api_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct AdminUserView {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub email: Option<String>,
    pub default_workspace_id: String,
    pub created_at: String,
    pub is_admin: bool,
    pub is_active: bool,
    pub token_count: usize,
    pub workspace_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct ServerConfigView {
    pub allow_registration: bool,
}

#[derive(InputObject)]
pub struct AdminCreateUserInput {
    pub username: String,
    pub password: Option<String>,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub is_admin: Option<bool>,
    pub token_name: Option<String>,
}

#[derive(InputObject)]
pub struct AdminUpdateUserInput {
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub is_admin: Option<bool>,
    pub is_active: Option<bool>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct GqlLabel {
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct GqlSavedFilter {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub query: String,
    pub color: Option<String>,
    #[serde(default)]
    pub sort_key: String,
    #[serde(default)]
    pub task_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, SimpleObject)]
pub struct GqlWorkspaceEvent {
    pub workspace_id: String,
    pub event_type: String,
    pub entity_id: Option<String>,
    pub current_seq: Option<u64>,
    pub timestamp: String,
}


// ============================================================================
// GraphQL DataLoaders & Graph Schema (`async-graphql`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SimpleObject)]
pub struct WorkspaceMemberDetailView {
    pub ok: bool,
    pub user_id: String,
    pub username: String,
    pub display_name: String,
    pub email: Option<String>,
    pub role: WorkspaceRole,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceMemberRecord {
    pub workspace_id: Uuid,
    pub user_id: Uuid,
    pub role: WorkspaceRole,
}

