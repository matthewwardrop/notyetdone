use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};

use async_graphql::dataloader::{DataLoader, HashMapCache, Loader};
use nyd_core::{ProjectView, TaskView};
use uuid::Uuid;

use crate::error::ServerError;
use crate::store::ServerStore;
use crate::types::{UserView, WorkspaceMemberRecord};
use crate::RestWorkspaceView;

#[derive(Debug, Default)]
pub struct LoaderStats {
    pub user_lookups: AtomicUsize,
    pub workspace_lookups: AtomicUsize,
    pub project_lookups: AtomicUsize,
    pub task_lookups: AtomicUsize,
    pub workspace_projects_lookups: AtomicUsize,
    pub workspace_tasks_lookups: AtomicUsize,
    pub workspace_members_lookups: AtomicUsize,
    pub project_children_lookups: AtomicUsize,
    pub project_tasks_lookups: AtomicUsize,
    pub subtasks_lookups: AtomicUsize,
}

#[derive(Clone)]
pub struct UserBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for UserBatchLoader {
    type Value = UserView;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .user_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        self.store
            .get_users_batch(self.actor_id, keys)
            .map_err(Arc::new)
    }
}

#[derive(Clone)]
pub struct WorkspaceBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for WorkspaceBatchLoader {
    type Value = RestWorkspaceView;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .workspace_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        self.store
            .get_workspaces_batch(self.actor_id, keys)
            .map_err(Arc::new)
    }
}

#[derive(Clone)]
pub struct ProjectBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for ProjectBatchLoader {
    type Value = ProjectView;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .project_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        self.store
            .get_projects_batch(self.actor_id, keys)
            .map_err(Arc::new)
    }
}

#[derive(Clone)]
pub struct TaskBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for TaskBatchLoader {
    type Value = TaskView;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .task_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        self.store
            .get_tasks_batch(self.actor_id, keys)
            .map_err(Arc::new)
    }
}

#[derive(Clone)]
pub struct WorkspaceProjectsBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for WorkspaceProjectsBatchLoader {
    type Value = Vec<ProjectView>;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .workspace_projects_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        let mut out = HashMap::with_capacity(keys.len());
        for &ws_id in keys {
            let projs = self
                .store
                .list_projects(self.actor_id, ws_id)
                .map_err(Arc::new)?;
            out.insert(ws_id, projs);
        }
        Ok(out)
    }
}

#[derive(Clone)]
pub struct WorkspaceTasksBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for WorkspaceTasksBatchLoader {
    type Value = Vec<TaskView>;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .workspace_tasks_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        let mut out = HashMap::with_capacity(keys.len());
        for &ws_id in keys {
            let tasks = self
                .store
                .list_tasks(self.actor_id, ws_id)
                .map_err(Arc::new)?;
            out.insert(ws_id, tasks);
        }
        Ok(out)
    }
}

#[derive(Clone)]
pub struct WorkspaceMembersBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for WorkspaceMembersBatchLoader {
    type Value = Vec<WorkspaceMemberRecord>;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .workspace_members_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        self.store
            .get_workspace_members_batch(self.actor_id, keys)
            .map_err(Arc::new)
    }
}

#[derive(Clone)]
pub struct ProjectChildrenBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for ProjectChildrenBatchLoader {
    type Value = Vec<ProjectView>;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .project_children_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        self.store
            .get_project_children_batch(self.actor_id, keys)
            .map_err(Arc::new)
    }
}

#[derive(Clone)]
pub struct ProjectTasksBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for ProjectTasksBatchLoader {
    type Value = Vec<TaskView>;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .project_tasks_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        self.store
            .get_project_tasks_batch(self.actor_id, keys)
            .map_err(Arc::new)
    }
}

#[derive(Clone)]
pub struct SubtasksBatchLoader {
    store: Arc<ServerStore>,
    actor_id: Uuid,
    stats: Arc<LoaderStats>,
}

impl Loader<Uuid> for SubtasksBatchLoader {
    type Value = Vec<TaskView>;
    type Error = Arc<ServerError>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        self.stats
            .subtasks_lookups
            .fetch_add(keys.len(), Ordering::SeqCst);
        self.store
            .get_subtasks_batch(self.actor_id, keys)
            .map_err(Arc::new)
    }
}

pub struct GraphQlLoaders {
    pub users: DataLoader<UserBatchLoader, HashMapCache>,
    pub workspaces: DataLoader<WorkspaceBatchLoader, HashMapCache>,
    pub projects: DataLoader<ProjectBatchLoader, HashMapCache>,
    pub tasks: DataLoader<TaskBatchLoader, HashMapCache>,
    pub workspace_projects: DataLoader<WorkspaceProjectsBatchLoader, HashMapCache>,
    pub workspace_tasks: DataLoader<WorkspaceTasksBatchLoader, HashMapCache>,
    pub workspace_members: DataLoader<WorkspaceMembersBatchLoader, HashMapCache>,
    pub project_children: DataLoader<ProjectChildrenBatchLoader, HashMapCache>,
    pub project_tasks: DataLoader<ProjectTasksBatchLoader, HashMapCache>,
    pub subtasks: DataLoader<SubtasksBatchLoader, HashMapCache>,
    pub stats: Arc<LoaderStats>,
}

impl GraphQlLoaders {
    pub fn new(store: Arc<ServerStore>, actor_id: Uuid, stats: Arc<LoaderStats>) -> Self {
        Self {
            users: DataLoader::with_cache(
                UserBatchLoader {
                    store: store.clone(),
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            workspaces: DataLoader::with_cache(
                WorkspaceBatchLoader {
                    store: store.clone(),
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            projects: DataLoader::with_cache(
                ProjectBatchLoader {
                    store: store.clone(),
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            tasks: DataLoader::with_cache(
                TaskBatchLoader {
                    store: store.clone(),
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            workspace_projects: DataLoader::with_cache(
                WorkspaceProjectsBatchLoader {
                    store: store.clone(),
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            workspace_tasks: DataLoader::with_cache(
                WorkspaceTasksBatchLoader {
                    store: store.clone(),
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            workspace_members: DataLoader::with_cache(
                WorkspaceMembersBatchLoader {
                    store: store.clone(),
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            project_children: DataLoader::with_cache(
                ProjectChildrenBatchLoader {
                    store: store.clone(),
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            project_tasks: DataLoader::with_cache(
                ProjectTasksBatchLoader {
                    store: store.clone(),
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            subtasks: DataLoader::with_cache(
                SubtasksBatchLoader {
                    store,
                    actor_id,
                    stats: stats.clone(),
                },
                tokio::spawn,
                HashMapCache::default(),
            ),
            stats,
        }
    }

    pub async fn prime_users(&self, list: &[UserView]) {
        let entries: HashMap<Uuid, UserView> = list
            .iter()
            .filter_map(|u| Uuid::parse_str(&u.id).ok().map(|id| (id, u.clone())))
            .collect();
        self.users.feed_many(entries).await;
    }

    pub async fn prime_workspaces(&self, list: &[RestWorkspaceView]) {
        let entries: HashMap<Uuid, RestWorkspaceView> =
            list.iter().map(|w| (w.id, w.clone())).collect();
        self.workspaces.feed_many(entries).await;
    }

    pub async fn prime_projects(&self, list: &[ProjectView]) {
        let entries: HashMap<Uuid, ProjectView> = list
            .iter()
            .filter_map(|p| Uuid::parse_str(&p.id).ok().map(|id| (id, p.clone())))
            .collect();
        self.projects.feed_many(entries).await;
    }

    pub async fn prime_workspace_projects(&self, list: &[ProjectView]) {
        self.prime_projects(list).await;
        let mut by_parent: HashMap<Uuid, Vec<ProjectView>> = list
            .iter()
            .filter_map(|p| Uuid::parse_str(&p.id).ok().map(|id| (id, Vec::new())))
            .collect();
        for p in list {
            if let Some(parent_str) = &p.effective_parent_id {
                if let Ok(pid) = Uuid::parse_str(parent_str) {
                    by_parent.entry(pid).or_default().push(p.clone());
                }
            }
        }
        self.project_children.feed_many(by_parent).await;
    }

    pub async fn prime_tasks(&self, list: &[TaskView]) {
        let entries: HashMap<Uuid, TaskView> = list
            .iter()
            .filter_map(|t| Uuid::parse_str(&t.id).ok().map(|id| (id, t.clone())))
            .collect();
        self.tasks.feed_many(entries).await;
    }

    pub async fn prime_workspace_tasks(&self, list: &[TaskView]) {
        self.prime_tasks(list).await;
        let mut by_parent: HashMap<Uuid, Vec<TaskView>> = list
            .iter()
            .filter_map(|t| Uuid::parse_str(&t.id).ok().map(|id| (id, Vec::new())))
            .collect();
        let mut by_project: HashMap<Uuid, Vec<TaskView>> = HashMap::new();
        for t in list {
            if let Some(parent_str) = &t.parent_task_id {
                if let Ok(pid) = Uuid::parse_str(parent_str) {
                    by_parent.entry(pid).or_default().push(t.clone());
                }
            }
            if let Some(proj_str) = &t.project_id {
                if let Ok(proj_id) = Uuid::parse_str(proj_str) {
                    by_project.entry(proj_id).or_default().push(t.clone());
                }
            }
        }
        self.subtasks.feed_many(by_parent).await;
        if !by_project.is_empty() {
            self.project_tasks.feed_many(by_project).await;
        }
    }
}

