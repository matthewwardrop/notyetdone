use async_graphql::{Context, Object, Schema, Subscription};
use uuid::Uuid;

use super::loaders::GraphQlLoaders;
use super::pagination::{paginate_workspaces, GqlWorkspaceConnection};
use super::types::{
    GqlMeMutation, GqlRegisterUserInput, GqlWorkspace,
    GqlWorkspaceMutation,
};
use crate::types::{
    AdminCreateUserInput, AdminUpdateUserInput, AdminUserView, CreatedApiToken, GqlWorkspaceEvent,
    MeView, RegisteredUserResponse, ServerConfigView, UserView, WorkspaceRole,
};
use crate::{AppState, RestWorkspaceView};

pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// Authenticated user's own profile (`Me`), including private API tokens, email, and workspaces.
    async fn me(&self, ctx: &Context<'_>) -> async_graphql::Result<MeView> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        Ok(state.store.get_me(actor_id)?)
    }

    /// Public user lookup (`User`: `id`, `username`, `displayName` only).
    /// Only resolves users who share at least one workspace with the caller (or the caller themselves).
    async fn user(&self, ctx: &Context<'_>, id: String) -> async_graphql::Result<Option<UserView>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let uid = Uuid::parse_str(&id)?;
        loaders
            .users
            .load_one(uid)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))
    }

    async fn workspace(
        &self,
        ctx: &Context<'_>,
        id: String,
    ) -> async_graphql::Result<Option<GqlWorkspace>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let ws_id = Uuid::parse_str(&id)?;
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

    /// List all registered users across the server (admin only).
    async fn admin_users(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<AdminUserView>> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        Ok(state.store.list_all_users(actor_id)?)
    }

    /// Get server configuration (admin only).
    async fn admin_config(&self, ctx: &Context<'_>) -> async_graphql::Result<ServerConfigView> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        Ok(state.store.get_admin_config(actor_id)?)
    }
}

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn register_user(
        &self,
        ctx: &Context<'_>,
        input: GqlRegisterUserInput,
    ) -> async_graphql::Result<RegisteredUserResponse> {
        let state = ctx.data::<AppState>()?;
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let display = input
            .display_name
            .as_deref()
            .unwrap_or(input.username.as_str());
        let res = state.store.register_user(
            &input.username,
            display,
            input.email.as_deref(),
            input.token_name.as_deref(),
        )?;
        let public_user = UserView {
            id: res.user.id.clone(),
            username: res.user.username.clone(),
            display_name: res.user.display_name.clone(),
        };
        loaders.prime_users(std::slice::from_ref(&public_user)).await;
        if let Ok(ws_id) = Uuid::parse_str(&res.default_workspace.id) {
            loaders
                .workspaces
                .feed_one(
                    ws_id,
                    RestWorkspaceView {
                        id: ws_id,
                        name: res.default_workspace.name.clone(),
                        role: Some(WorkspaceRole::Owner),
                    },
                )
                .await;
        }
        Ok(res)
    }

    async fn me(&self, ctx: &Context<'_>) -> async_graphql::Result<GqlMeMutation> {
        let actor_id = *ctx.data::<Uuid>()?;
        Ok(GqlMeMutation { actor_id })
    }

    async fn create_workspace(
        &self,
        ctx: &Context<'_>,
        name: String,
    ) -> async_graphql::Result<GqlWorkspace> {
        let state = ctx.data::<AppState>()?;
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let ws_id = state.store.create_workspace(actor_id, &name)?;
        loaders
            .workspaces
            .feed_one(
                ws_id,
                RestWorkspaceView {
                    id: ws_id,
                    name: name.clone(),
                    role: Some(WorkspaceRole::Owner),
                },
            )
            .await;
        Ok(GqlWorkspace {
            id: ws_id.to_string(),
            name,
        })
    }

    async fn workspace(
        &self,
        ctx: &Context<'_>,
        id: String,
    ) -> async_graphql::Result<GqlWorkspaceMutation> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let ws_id = Uuid::parse_str(&id)?;
        let _ = loaders
            .workspaces
            .load_one(ws_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?
            .ok_or_else(|| {
                async_graphql::Error::new(format!("workspace {ws_id} not found or access denied"))
            })?;
        Ok(GqlWorkspaceMutation {
            workspace_id: ws_id,
        })
    }

    async fn admin_create_user(
        &self,
        ctx: &Context<'_>,
        input: AdminCreateUserInput,
    ) -> async_graphql::Result<RegisteredUserResponse> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let display = input.display_name.as_deref().unwrap_or(&input.username);
        Ok(state.store.admin_create_user(
            actor_id,
            &input.username,
            display,
            input.email.as_deref(),
            input.password.as_deref(),
            input.token_name.as_deref(),
            input.is_admin.unwrap_or(false),
        )?)
    }

    async fn admin_update_user(
        &self,
        ctx: &Context<'_>,
        user_id: String,
        input: AdminUpdateUserInput,
    ) -> async_graphql::Result<AdminUserView> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let target_id = Uuid::parse_str(&user_id)?;
        Ok(state.store.admin_update_user(
            actor_id,
            target_id,
            input.display_name,
            input.email,
            input.is_admin,
            input.is_active,
            input.password,
        )?)
    }

    async fn admin_set_user_password(
        &self,
        ctx: &Context<'_>,
        user_id: String,
        password: String,
    ) -> async_graphql::Result<bool> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let target_id = Uuid::parse_str(&user_id)?;
        state.store.admin_set_user_password(actor_id, target_id, &password)?;
        Ok(true)
    }

    async fn admin_delete_user(
        &self,
        ctx: &Context<'_>,
        user_id: String,
    ) -> async_graphql::Result<bool> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let target_id = Uuid::parse_str(&user_id)?;
        state.store.admin_delete_user(actor_id, target_id)?;
        Ok(true)
    }

    async fn admin_create_user_token(
        &self,
        ctx: &Context<'_>,
        user_id: String,
        name: Option<String>,
    ) -> async_graphql::Result<CreatedApiToken> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let target_id = Uuid::parse_str(&user_id)?;
        Ok(state.store.admin_create_token_for_user(
            actor_id,
            target_id,
            name.as_deref(),
        )?)
    }

    async fn admin_set_registration_allowed(
        &self,
        ctx: &Context<'_>,
        allowed: bool,
    ) -> async_graphql::Result<ServerConfigView> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        Ok(state.store.set_registration_allowed(actor_id, allowed)?)
    }
}

pub struct SubscriptionRoot;

#[Subscription]
impl SubscriptionRoot {
    /// Live workspace events stream.
    async fn workspace_events(
        &self,
        ctx: &Context<'_>,
        workspace_id: String,
    ) -> impl futures_util::Stream<Item = GqlWorkspaceEvent> {
        let state = ctx.data_unchecked::<AppState>();
        let rx = state.store.subscribe_workspace_events();
        let target_ws = workspace_id.trim().to_lowercase();
        futures_util::stream::unfold(rx, move |mut rx| {
            let ws = target_ws.clone();
            async move {
                loop {
                    match rx.recv().await {
                        Ok(evt) => {
                            if evt.workspace_id.trim().to_lowercase() == ws {
                                return Some((evt, rx));
                            }
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => return None,
                    }
                }
            }
        })
    }
}

pub type NydGraphQLSchema = Schema<QueryRoot, MutationRoot, SubscriptionRoot>;
pub type TaskDbGraphQLSchema = NydGraphQLSchema;

