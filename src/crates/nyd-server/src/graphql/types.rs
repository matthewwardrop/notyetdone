use async_graphql::{Context, InputObject, Object, SimpleObject};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use nyd_core::{
    ProjectView, TaskDeadlineView, TaskDueView, TaskDurationView,
    TaskView, UpdateTaskInput,
};
use uuid::Uuid;

use super::loaders::GraphQlLoaders;
use super::pagination::{
    paginate_projects, paginate_tasks, GqlProjectConnection, GqlTaskConnection,
};
use crate::types::{
    CreatedApiToken, GqlLabel, GqlSavedFilter, UserView, WorkspaceMemberRecord, WorkspaceRole,
};
use crate::AppState;

#[derive(Clone)]
pub struct GqlWorkspaceMember {
    pub inner: WorkspaceMemberRecord,
}

impl From<WorkspaceMemberRecord> for GqlWorkspaceMember {
    fn from(inner: WorkspaceMemberRecord) -> Self {
        Self { inner }
    }
}

#[Object]
impl GqlWorkspaceMember {
    async fn user(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<UserView>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        loaders
            .users
            .load_one(self.inner.user_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))
    }

    async fn workspace(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<GqlWorkspace>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let ws = loaders
            .workspaces
            .load_one(self.inner.workspace_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?;
        Ok(ws.map(|w| GqlWorkspace {
            id: w.id.to_string(),
            name: w.name,
        }))
    }

    async fn role(&self) -> WorkspaceRole {
        self.inner.role
    }
}

#[derive(SimpleObject, Clone)]
pub struct GqlTaskDue {
    pub date: String,
    pub datetime: Option<String>,
    pub timezone: Option<String>,
    pub string: Option<String>,
    pub lang: Option<String>,
    pub is_recurring: bool,
}

impl From<TaskDueView> for GqlTaskDue {
    fn from(v: TaskDueView) -> Self {
        Self {
            date: v.date,
            datetime: v.datetime,
            timezone: v.timezone,
            string: v.string,
            lang: v.lang,
            is_recurring: v.is_recurring,
        }
    }
}

#[derive(SimpleObject, Clone)]
pub struct GqlTaskDeadline {
    pub date: String,
    pub lang: Option<String>,
}

impl From<TaskDeadlineView> for GqlTaskDeadline {
    fn from(v: TaskDeadlineView) -> Self {
        Self {
            date: v.date,
            lang: v.lang,
        }
    }
}

#[derive(SimpleObject, Clone)]
pub struct GqlTaskDuration {
    pub amount: u32,
    pub unit: String,
}

impl From<TaskDurationView> for GqlTaskDuration {
    fn from(v: TaskDurationView) -> Self {
        Self {
            amount: v.amount,
            unit: v.unit,
        }
    }
}

#[derive(Clone)]
pub struct GqlTask {
    pub inner: TaskView,
}

impl From<TaskView> for GqlTask {
    fn from(inner: TaskView) -> Self {
        Self { inner }
    }
}

#[Object]
impl GqlTask {
    async fn id(&self) -> &str {
        &self.inner.id
    }

    async fn workspace(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<GqlWorkspace>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let ws_id = Uuid::parse_str(&self.inner.workspace_id)?;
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

    async fn project(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<GqlProject>> {
        let Some(proj_str) = &self.inner.project_id else {
            return Ok(None);
        };
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let proj_id = Uuid::parse_str(proj_str)?;
        let proj = loaders
            .projects
            .load_one(proj_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?;
        Ok(proj.map(GqlProject::from))
    }

    async fn parent(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<GqlTask>> {
        let Some(parent_str) = &self.inner.parent_task_id else {
            return Ok(None);
        };
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let parent_id = Uuid::parse_str(parent_str)?;
        let parent = loaders
            .tasks
            .load_one(parent_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?;
        Ok(parent.map(GqlTask::from))
    }

    async fn subtasks(
        &self,
        ctx: &Context<'_>,
        first: Option<usize>,
        after: Option<String>,
        offset: Option<usize>,
    ) -> async_graphql::Result<GqlTaskConnection> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let tid = Uuid::parse_str(&self.inner.id)?;
        let list = loaders
            .subtasks
            .load_one(tid)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?
            .unwrap_or_default();
        loaders.prime_tasks(&list).await;
        let items: Vec<GqlTask> = list.into_iter().map(GqlTask::from).collect();
        Ok(paginate_tasks(items, first, after, offset))
    }

    async fn children(
        &self,
        ctx: &Context<'_>,
        first: Option<usize>,
        after: Option<String>,
        offset: Option<usize>,
    ) -> async_graphql::Result<GqlTaskConnection> {
        self.subtasks(ctx, first, after, offset).await
    }

    async fn creator(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<UserView>> {
        let Some(uid_str) = &self.inner.creator_id else {
            return Ok(None);
        };
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let uid = Uuid::parse_str(uid_str)?;
        loaders
            .users
            .load_one(uid)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))
    }

    async fn assignee(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<UserView>> {
        let Some(uid_str) = &self.inner.assignee_id else {
            return Ok(None);
        };
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let uid = Uuid::parse_str(uid_str)?;
        loaders
            .users
            .load_one(uid)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))
    }

    async fn assigner(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<UserView>> {
        let Some(uid_str) = &self.inner.assigner_id else {
            return Ok(None);
        };
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let uid = Uuid::parse_str(uid_str)?;
        loaders
            .users
            .load_one(uid)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))
    }

    async fn completed_by(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<UserView>> {
        let Some(uid_str) = &self.inner.completed_by_id else {
            return Ok(None);
        };
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let uid = Uuid::parse_str(uid_str)?;
        loaders
            .users
            .load_one(uid)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))
    }

    async fn assignees(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<UserView>> {
        if self.inner.assignees.is_empty() {
            return Ok(Vec::new());
        }
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let uids: Vec<Uuid> = self
            .inner
            .assignees
            .iter()
            .filter_map(|s| Uuid::parse_str(s).ok())
            .collect();
        let map = loaders
            .users
            .load_many(uids.clone())
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?;
        Ok(uids.into_iter().filter_map(|id| map.get(&id).cloned()).collect())
    }

    async fn title(&self) -> &str {
        &self.inner.title
    }

    async fn description(&self) -> &str {
        &self.inner.description
    }

    async fn status(&self) -> &str {
        &self.inner.status
    }

    async fn is_completed(&self) -> bool {
        self.inner.is_completed
    }

    async fn priority(&self) -> Option<i16> {
        self.inner.priority
    }

    async fn sort_key(&self) -> &str {
        &self.inner.sort_key
    }

    async fn day_order(&self) -> Option<i32> {
        self.inner.day_order
    }

    async fn is_collapsed(&self) -> bool {
        self.inner.is_collapsed
    }

    async fn start_date(&self) -> Option<&str> {
        self.inner.start_date.as_deref()
    }

    async fn due_date(&self) -> Option<&str> {
        self.inner.due_date.as_deref()
    }

    async fn due(&self) -> Option<GqlTaskDue> {
        self.inner.due.clone().map(GqlTaskDue::from)
    }

    async fn deadline(&self) -> Option<GqlTaskDeadline> {
        self.inner.deadline.clone().map(GqlTaskDeadline::from)
    }

    async fn duration(&self) -> Option<GqlTaskDuration> {
        self.inner.duration.clone().map(GqlTaskDuration::from)
    }

    async fn completed_at(&self) -> Option<&str> {
        self.inner.completed_at.as_deref()
    }

    async fn tags(&self) -> &[String] {
        &self.inner.tags
    }

    async fn labels(&self) -> &[String] {
        &self.inner.labels
    }

    async fn url(&self) -> Option<&str> {
        self.inner.url.as_deref()
    }

    async fn created_at(&self) -> &str {
        &self.inner.created_at
    }

    async fn updated_at(&self) -> &str {
        &self.inner.updated_at
    }
}

#[derive(Clone)]
pub struct GqlProject {
    pub inner: ProjectView,
}

impl From<ProjectView> for GqlProject {
    fn from(inner: ProjectView) -> Self {
        Self { inner }
    }
}

#[Object]
impl GqlProject {
    async fn id(&self) -> &str {
        &self.inner.id
    }

    async fn workspace(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<GqlWorkspace>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let ws_id = Uuid::parse_str(&self.inner.workspace_id)?;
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

    /// Cycle-resolved effective parent project in the workspace hierarchy.
    async fn parent(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<GqlProject>> {
        let Some(parent_str) = &self.inner.effective_parent_id else {
            return Ok(None);
        };
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let parent_id = Uuid::parse_str(parent_str)?;
        let proj = loaders
            .projects
            .load_one(parent_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?;
        Ok(proj.map(GqlProject::from))
    }

    /// Raw parent project pointer recorded in the CRDT before deterministic cycle resolution.
    async fn raw_parent(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<GqlProject>> {
        let Some(parent_str) = &self.inner.raw_parent_id else {
            return Ok(None);
        };
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let parent_id = Uuid::parse_str(parent_str)?;
        let proj = loaders
            .projects
            .load_one(parent_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?;
        Ok(proj.map(GqlProject::from))
    }

    async fn children(
        &self,
        ctx: &Context<'_>,
        first: Option<usize>,
        after: Option<String>,
        offset: Option<usize>,
    ) -> async_graphql::Result<GqlProjectConnection> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let pid = Uuid::parse_str(&self.inner.id)?;
        let list = loaders
            .project_children
            .load_one(pid)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?
            .unwrap_or_default();
        loaders.prime_projects(&list).await;
        let items: Vec<GqlProject> = list.into_iter().map(GqlProject::from).collect();
        Ok(paginate_projects(items, first, after, offset))
    }

    async fn tasks(
        &self,
        ctx: &Context<'_>,
        first: Option<usize>,
        after: Option<String>,
        offset: Option<usize>,
    ) -> async_graphql::Result<GqlTaskConnection> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let pid = Uuid::parse_str(&self.inner.id)?;
        let list = loaders
            .project_tasks
            .load_one(pid)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?
            .unwrap_or_default();
        loaders.prime_tasks(&list).await;
        let items: Vec<GqlTask> = list.into_iter().map(GqlTask::from).collect();
        Ok(paginate_tasks(items, first, after, offset))
    }

    async fn has_cycle_conflict(&self) -> bool {
        self.inner.has_cycle_conflict
    }

    async fn name(&self) -> &str {
        &self.inner.name
    }

    async fn description(&self) -> &str {
        &self.inner.description
    }

    async fn status(&self) -> &str {
        &self.inner.status
    }

    async fn priority(&self) -> Option<i16> {
        self.inner.priority
    }

    async fn sort_key(&self) -> &str {
        &self.inner.sort_key
    }

    async fn tags(&self) -> &[String] {
        &self.inner.tags
    }
}

/// Input for `updateTask(id: ..., input: ...)`. Does NOT allow changing the task's `id`.
#[derive(InputObject, Default)]
pub struct GqlUpdateTaskInput {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub priority: Option<i16>,
    pub project_id: Option<String>,
    #[graphql(default)]
    pub clear_project: bool,
    pub parent_id: Option<String>,
    #[graphql(default)]
    pub clear_parent: bool,
    pub assignee_id: Option<String>,
    #[graphql(default)]
    pub add_tags: Vec<String>,
    #[graphql(default)]
    pub remove_tags: Vec<String>,
    #[graphql(default)]
    pub add_labels: Vec<String>,
    #[graphql(default)]
    pub remove_labels: Vec<String>,
    #[graphql(default)]
    pub add_assignees: Vec<String>,
    #[graphql(default)]
    pub remove_assignees: Vec<String>,
    pub sort_key: Option<String>,
    pub due_date: Option<String>,
    pub due_datetime: Option<String>,
    pub due_timezone: Option<String>,
    pub due_string: Option<String>,
    pub is_recurring: Option<bool>,
    pub deadline: Option<String>,
}

/// Input for `updateProject(id: ..., input: ...)`. Does NOT allow changing the project's `id`.
#[derive(InputObject, Default)]
pub struct GqlUpdateProjectInput {
    pub name: Option<String>,
    pub description: Option<String>,
    pub parent_id: Option<String>,
    #[graphql(default)]
    pub clear_parent: bool,
    pub status: Option<String>,
    pub priority: Option<i16>,
    pub sort_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GqlWorkspace {
    pub id: String,
    pub name: String,
}

#[Object]
impl GqlWorkspace {
    async fn id(&self) -> &str {
        &self.id
    }

    async fn name(&self) -> &str {
        &self.name
    }

    /// Current workspace sync sequence number / watermark.
    async fn current_seq(&self, ctx: &Context<'_>) -> async_graphql::Result<u64> {
        let state = ctx.data::<AppState>()?;
        let ws_id = Uuid::parse_str(&self.id)?;
        let mut conn = state.store.conn().map_err(|e| async_graphql::Error::new(e.to_string()))?;
        let seq = crate::db::get_workspace_seq(&mut conn, &ws_id.to_string()).unwrap_or(0);
        Ok(seq as u64)
    }

    /// Role of the currently authenticated user in this workspace.
    async fn role(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<WorkspaceRole>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let ws_id = Uuid::parse_str(&self.id)?;
        let members = loaders
            .workspace_members
            .load_one(ws_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?
            .unwrap_or_default();
        Ok(members
            .into_iter()
            .find(|m| m.user_id == actor_id)
            .map(|m| m.role))
    }

    /// All members and their roles in this workspace.
    async fn members(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<GqlWorkspaceMember>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let ws_id = Uuid::parse_str(&self.id)?;
        let members = loaders
            .workspace_members
            .load_one(ws_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?
            .unwrap_or_default();
        Ok(members.into_iter().map(GqlWorkspaceMember::from).collect())
    }

    async fn task(&self, ctx: &Context<'_>, id: String) -> async_graphql::Result<Option<GqlTask>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let task_id = Uuid::parse_str(&id)?;
        let task = loaders
            .tasks
            .load_one(task_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?;
        Ok(task
            .filter(|t| t.workspace_id == self.id)
            .map(GqlTask::from))
    }

    async fn tasks(
        &self,
        ctx: &Context<'_>,
        filter: Option<String>,
        tz_offset: Option<i32>,
        first: Option<usize>,
        after: Option<String>,
        offset: Option<usize>,
    ) -> async_graphql::Result<GqlTaskConnection> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let ws_id = Uuid::parse_str(&self.id)?;
        let tasks = if let Some(f) = filter.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let state = ctx.data::<AppState>()?;
            let actor_id = *ctx.data::<Uuid>()?;
            state.store.filter_tasks(actor_id, ws_id, f, tz_offset)?
        } else {
            loaders
                .workspace_tasks
                .load_one(ws_id)
                .await
                .map_err(|e| async_graphql::Error::new(e.to_string()))?
                .unwrap_or_default()
        };
        loaders.prime_workspace_tasks(&tasks).await;
        let items: Vec<GqlTask> = tasks.into_iter().map(GqlTask::from).collect();
        Ok(paginate_tasks(items, first, after, offset))
    }

    async fn project(
        &self,
        ctx: &Context<'_>,
        id: String,
    ) -> async_graphql::Result<Option<GqlProject>> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let proj_id = Uuid::parse_str(&id)?;
        let proj = loaders
            .projects
            .load_one(proj_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?;
        Ok(proj
            .filter(|p| p.workspace_id == self.id)
            .map(GqlProject::from))
    }

    async fn projects(
        &self,
        ctx: &Context<'_>,
        first: Option<usize>,
        after: Option<String>,
        offset: Option<usize>,
    ) -> async_graphql::Result<GqlProjectConnection> {
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let ws_id = Uuid::parse_str(&self.id)?;
        let projects = loaders
            .workspace_projects
            .load_one(ws_id)
            .await
            .map_err(|e| async_graphql::Error::new(e.to_string()))?
            .unwrap_or_default();
        loaders.prime_workspace_projects(&projects).await;
        let items: Vec<GqlProject> = projects.into_iter().map(GqlProject::from).collect();
        Ok(paginate_projects(items, first, after, offset))
    }

    /// Labels belonging to this workspace or associated with any of its tasks.
    async fn labels(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<GqlLabel>> {
        let state = ctx.data::<AppState>()?;
        let ws_id = Uuid::parse_str(&self.id)?;
        Ok(state.store.list_workspace_labels(ws_id)?)
    }

    /// Saved filters belonging to this workspace.
    async fn filters(
        &self,
        ctx: &Context<'_>,
        tz_offset: Option<i32>,
    ) -> async_graphql::Result<Vec<GqlSavedFilter>> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let ws_id = Uuid::parse_str(&self.id)?;
        Ok(state
            .store
            .list_workspace_filters(actor_id, ws_id, tz_offset)?)
    }

    /// Count open tasks matching each arbitrary filter query in a single pass.
    async fn filter_counts(
        &self,
        ctx: &Context<'_>,
        queries: Vec<String>,
        tz_offset: Option<i32>,
    ) -> async_graphql::Result<Vec<i64>> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let ws_id = Uuid::parse_str(&self.id)?;
        Ok(state
            .store
            .count_filter_queries(actor_id, ws_id, &queries, tz_offset)?)
    }

    /// Deleted tasks in this workspace (for Trash view).
    async fn deleted_tasks(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<GqlTask>> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let ws_id = Uuid::parse_str(&self.id)?;
        let tasks = state.store.list_deleted_tasks(actor_id, ws_id)?;
        Ok(tasks.into_iter().map(GqlTask::from).collect())
    }
}

pub struct GqlWorkspaceMutation {
    pub workspace_id: Uuid,
}

#[Object]
impl GqlWorkspaceMutation {
    async fn id(&self) -> String {
        self.workspace_id.to_string()
    }

    async fn create_task(
        &self,
        ctx: &Context<'_>,
        input: GqlCreateTaskInput,
    ) -> async_graphql::Result<GqlTask> {
        let state = ctx.data::<AppState>()?;
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let proj_id = match input.project_id {
            Some(s) => Some(Uuid::parse_str(&s)?),
            None => None,
        };
        let parent_id = match input.parent_id {
            Some(s) => Some(Uuid::parse_str(&s)?),
            None => None,
        };
        let assignee_id = match input.assignee_id {
            Some(s) => Some(Uuid::parse_str(&s)?),
            None => None,
        };
        let created = state.store.command_create_task_full(
            actor_id,
            self.workspace_id,
            proj_id,
            parent_id,
            assignee_id,
            &input.title,
            &input.description,
            input.priority,
        )?;
        loaders.prime_tasks(std::slice::from_ref(&created)).await;
        Ok(GqlTask::from(created))
    }

    async fn update_task(
        &self,
        ctx: &Context<'_>,
        id: String,
        input: GqlUpdateTaskInput,
    ) -> async_graphql::Result<GqlTask> {
        let state = ctx.data::<AppState>()?;
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let task_uuid = Uuid::parse_str(&id)?;

        if input.clear_parent {
            state
                .store
                .command_set_task_parent(actor_id, self.workspace_id, task_uuid, None)?;
        } else if let Some(pid_str) = &input.parent_id {
            let pid = Uuid::parse_str(pid_str)?;
            state.store.command_set_task_parent(
                actor_id,
                self.workspace_id,
                task_uuid,
                Some(pid),
            )?;
        }

        let due_view = if let Some(due_d) = &input.due_date {
            if due_d.trim().is_empty() {
                None
            } else {
                let existing_task = loaders.tasks.load_one(task_uuid).await.ok().flatten();
                let base_due = existing_task.and_then(|t| t.due);
                let is_recurring = input
                    .is_recurring
                    .unwrap_or_else(|| base_due.as_ref().map(|d| d.is_recurring).unwrap_or(false));
                let string = if is_recurring {
                    input
                        .due_string
                        .clone()
                        .filter(|s| !s.trim().is_empty())
                        .or_else(|| base_due.as_ref().and_then(|d| d.string.clone()))
                } else {
                    None
                };
                let datetime = match &input.due_datetime {
                    Some(dt) if dt.trim().is_empty() => None,
                    Some(dt) => Some(dt.trim().to_string()),
                    None => base_due.as_ref().and_then(|d| d.datetime.clone()),
                };
                let timezone = match &input.due_timezone {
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
        } else if input.due_string.is_some()
            || input.is_recurring.is_some()
            || input.due_datetime.is_some()
            || input.due_timezone.is_some()
        {
            let existing_task = loaders.tasks.load_one(task_uuid).await.ok().flatten();
            let base_due = existing_task.and_then(|t| t.due);
            let is_recurring = input
                .is_recurring
                .unwrap_or_else(|| base_due.as_ref().map(|d| d.is_recurring).unwrap_or(false));
            let string = if is_recurring {
                input
                    .due_string
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| base_due.as_ref().and_then(|d| d.string.clone()))
            } else {
                None
            };
            let date = base_due
                .as_ref()
                .map(|d| d.date.clone())
                .unwrap_or_else(|| Utc::now().format("%Y-%m-%d").to_string());
            let datetime = match &input.due_datetime {
                Some(dt) if dt.trim().is_empty() => None,
                Some(dt) => Some(dt.trim().to_string()),
                None => base_due.as_ref().and_then(|d| d.datetime.clone()),
            };
            let timezone = match &input.due_timezone {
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

        let updated = state.store.command_update_task(
            actor_id,
            UpdateTaskInput {
                workspace_id: self.workspace_id.to_string(),
                task_id: id,
                title: input.title,
                description: input.description,
                project_id: input.project_id,
                clear_project: input.clear_project,
                status: input.status,
                priority: input.priority,
                assignee_id: input.assignee_id,
                add_tags: input.add_tags,
                remove_tags: input.remove_tags,
                add_labels: input.add_labels,
                remove_labels: input.remove_labels,
                add_assignees: input.add_assignees,
                remove_assignees: input.remove_assignees,
                sort_key: input.sort_key,
                due_date: input.due_date,
                due: due_view,
                deadline: input.deadline.map(|d| TaskDeadlineView { date: d, lang: None }),
                ..Default::default()
            },
        )?;
        loaders.prime_tasks(std::slice::from_ref(&updated)).await;
        Ok(GqlTask::from(updated))
    }

    async fn create_project(
        &self,
        ctx: &Context<'_>,
        name: String,
        #[graphql(default)] description: String,
        parent_id: Option<String>,
    ) -> async_graphql::Result<GqlProject> {
        let state = ctx.data::<AppState>()?;
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let parent_uuid = match parent_id {
            Some(s) => Some(Uuid::parse_str(&s)?),
            None => None,
        };
        let created = state.store.command_create_project(
            actor_id,
            self.workspace_id,
            &name,
            &description,
            parent_uuid,
        )?;
        loaders.prime_projects(std::slice::from_ref(&created)).await;
        Ok(GqlProject::from(created))
    }

    async fn update_project(
        &self,
        ctx: &Context<'_>,
        id: String,
        input: GqlUpdateProjectInput,
    ) -> async_graphql::Result<GqlProject> {
        let state = ctx.data::<AppState>()?;
        let loaders = ctx.data::<GraphQlLoaders>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let project_uuid = Uuid::parse_str(&id)?;
        let parent_uuid = match &input.parent_id {
            Some(s) => Some(Uuid::parse_str(s)?),
            None => None,
        };
        let updated = state.store.command_update_project(
            actor_id,
            self.workspace_id,
            project_uuid,
            input.name.as_deref(),
            input.description.as_deref(),
            parent_uuid,
            input.clear_parent,
            input.status.as_deref(),
            input.priority,
            input.sort_key.as_deref(),
        )?;
        loaders.prime_projects(std::slice::from_ref(&updated)).await;
        Ok(GqlProject::from(updated))
    }

    async fn add_user(
        &self,
        ctx: &Context<'_>,
        user_id: String,
        role: WorkspaceRole,
    ) -> async_graphql::Result<GqlWorkspaceMember> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let target_uid = Uuid::parse_str(&user_id)?;
        let rec = state
            .store
            .add_workspace_user(actor_id, self.workspace_id, target_uid, role)?;
        Ok(GqlWorkspaceMember::from(rec))
    }

    async fn update_user(
        &self,
        ctx: &Context<'_>,
        user_id: String,
        role: WorkspaceRole,
    ) -> async_graphql::Result<GqlWorkspaceMember> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let target_uid = Uuid::parse_str(&user_id)?;
        let rec = state
            .store
            .update_workspace_user_role(actor_id, self.workspace_id, target_uid, role)?;
        Ok(GqlWorkspaceMember::from(rec))
    }

    async fn remove_user(
        &self,
        ctx: &Context<'_>,
        user_id: String,
    ) -> async_graphql::Result<bool> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let target_uid = Uuid::parse_str(&user_id)?;
        Ok(state
            .store
            .remove_workspace_user(actor_id, self.workspace_id, target_uid)?)
    }

    async fn create_label(
        &self,
        ctx: &Context<'_>,
        name: String,
        color: Option<String>,
    ) -> async_graphql::Result<GqlLabel> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let clean = name.trim();
        if clean.is_empty() {
            return Err(async_graphql::Error::new("label name cannot be empty"));
        }
        Ok(state
            .store
            .create_workspace_label(actor_id, self.workspace_id, clean, color.as_deref())?)
    }

    async fn delete_label(
        &self,
        ctx: &Context<'_>,
        name: String,
    ) -> async_graphql::Result<bool> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        Ok(state
            .store
            .delete_workspace_label(actor_id, self.workspace_id, name.trim())?)
    }

    async fn create_filter(
        &self,
        ctx: &Context<'_>,
        name: String,
        query: String,
        color: Option<String>,
        sort_key: Option<String>,
    ) -> async_graphql::Result<GqlSavedFilter> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        Ok(state.store.create_workspace_filter(
            actor_id,
            self.workspace_id,
            &name,
            &query,
            color.as_deref(),
            sort_key.as_deref(),
        )?)
    }

    async fn update_filter(
        &self,
        ctx: &Context<'_>,
        id: String,
        name: Option<String>,
        query: Option<String>,
        color: Option<String>,
        sort_key: Option<String>,
    ) -> async_graphql::Result<GqlSavedFilter> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let fid = Uuid::parse_str(&id)?;
        Ok(state.store.update_workspace_filter(
            actor_id,
            self.workspace_id,
            fid,
            name.as_deref(),
            query.as_deref(),
            color.as_deref(),
            sort_key.as_deref(),
        )?)
    }

    async fn delete_filter(
        &self,
        ctx: &Context<'_>,
        id: String,
    ) -> async_graphql::Result<bool> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let fid = Uuid::parse_str(&id)?;
        Ok(state
            .store
            .delete_workspace_filter(actor_id, self.workspace_id, fid)?)
    }

    async fn delete_task(
        &self,
        ctx: &Context<'_>,
        id: String,
        reason: Option<String>,
    ) -> async_graphql::Result<bool> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let task_uuid = Uuid::parse_str(&id)?;
        Ok(state.store.command_delete_task(
            actor_id,
            self.workspace_id,
            task_uuid,
            reason.as_deref(),
        )?)
    }

    async fn delete_project(
        &self,
        ctx: &Context<'_>,
        id: String,
        reason: Option<String>,
    ) -> async_graphql::Result<bool> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let project_uuid = Uuid::parse_str(&id)?;
        Ok(state.store.command_delete_project(
            actor_id,
            self.workspace_id,
            project_uuid,
            reason.as_deref(),
        )?)
    }

    async fn restore_task(
        &self,
        ctx: &Context<'_>,
        id: String,
    ) -> async_graphql::Result<GqlTask> {
        let state = ctx.data::<AppState>()?;
        let actor_id = *ctx.data::<Uuid>()?;
        let task_uuid = Uuid::parse_str(&id)?;
        let view = state.store.command_restore_task(actor_id, self.workspace_id, task_uuid)?;
        Ok(GqlTask::from(view))
    }
}

pub struct GqlMeMutation {
    pub actor_id: Uuid,
}

#[Object]
impl GqlMeMutation {
    async fn create_api_token(
        &self,
        ctx: &Context<'_>,
        name: String,
    ) -> async_graphql::Result<CreatedApiToken> {
        let state = ctx.data::<AppState>()?;
        Ok(state.store.create_api_token(self.actor_id, &name)?)
    }

    async fn change_password(
        &self,
        ctx: &Context<'_>,
        current_password: Option<String>,
        new_password: String,
    ) -> async_graphql::Result<bool> {
        let state = ctx.data::<AppState>()?;
        state.store.change_user_password(
            self.actor_id,
            current_password.as_deref(),
            &new_password,
        )?;
        Ok(true)
    }
}

#[derive(InputObject)]
pub struct GqlRegisterUserInput {
    pub username: String,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub token_name: Option<String>,
}

#[derive(InputObject)]
pub struct GqlCreateTaskInput {
    pub project_id: Option<String>,
    pub parent_id: Option<String>,
    pub assignee_id: Option<String>,
    pub title: String,
    #[graphql(default)]
    pub description: String,
    pub priority: Option<i16>,
}

