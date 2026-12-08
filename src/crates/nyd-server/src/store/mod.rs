pub mod auth;
pub mod entities;
pub mod projection;
pub mod sync;
pub mod workspaces;

pub use auth::{hash_api_token, hash_password, insert_api_token_tx, is_admin_tx, verify_password};
pub use entities::ServerWorkspaceStore;
pub use projection::{
    load_server_project_view, load_server_task_view, persist_and_project_document,
    project_server_task, reproject_server_projects,
};
pub use workspaces::{can_actor_manage_workspace_members_tx, get_member_role_tx};

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use uuid::Uuid;

use crate::db::{self, DbConn, DbPool};
use crate::{
    GqlWorkspaceEvent,
    ServerError,
};

/// How long a workspace's dirty state must remain stable (quiet) before
/// a coalesced workspace event is flushed to subscribers.
pub const EVENT_DEBOUNCE_STABLE_SECS: u64 = 5;

/// Maximum time a dirty workspace can wait before flushing an event even if
/// updates keep arriving continuously.
pub const EVENT_DEBOUNCE_MAX_WAIT_SECS: u64 = 30;

struct PendingWorkspaceEvent {
    latest_event: GqlWorkspaceEvent,
    first_dirty_at: Instant,
    last_updated_at: Instant,
    task_spawned: bool,
}

#[derive(Clone)]
pub struct ServerStore {
    pool: DbPool,
    event_tx: tokio::sync::broadcast::Sender<GqlWorkspaceEvent>,
    dirty_events: Arc<Mutex<HashMap<String, PendingWorkspaceEvent>>>,
}

impl ServerStore {
    pub fn conn(&self) -> Result<DbConn, ServerError> {
        self.pool.get()
    }

    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    pub fn open(path_or_url: &str) -> Result<Self, ServerError> {
        let pool = db::open_pool(path_or_url)?;
        let (event_tx, _) = tokio::sync::broadcast::channel(2048);
        Ok(Self {
            pool,
            event_tx,
            dirty_events: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    pub fn open_in_memory() -> Result<Self, ServerError> {
        Self::open(":memory:")
    }

    pub fn broadcast_workspace_event(&self, event: GqlWorkspaceEvent) {
        let _ = self.event_tx.send(event);
    }

    /// Record a workspace as dirty and flush a single coalesced event once
    /// updates have been stable for `EVENT_DEBOUNCE_STABLE_SECS` or after
    /// `EVENT_DEBOUNCE_MAX_WAIT_SECS` since the first un-flushed update.
    pub fn broadcast_workspace_event_debounced(&self, event: GqlWorkspaceEvent) {
        let ws_key = event.workspace_id.clone();
        let now = Instant::now();
        let should_spawn = {
            let mut map = self.dirty_events.lock().unwrap();
            let entry = map.entry(ws_key.clone()).or_insert_with(|| PendingWorkspaceEvent {
                latest_event: event.clone(),
                first_dirty_at: now,
                last_updated_at: now,
                task_spawned: false,
            });
            entry.latest_event = event;
            entry.last_updated_at = now;
            if !entry.task_spawned {
                entry.task_spawned = true;
                true
            } else {
                false
            }
        };

        if !should_spawn {
            return;
        }

        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            // Synchronous / non-Tokio caller: flush immediately
            if let Some(pending) = self.dirty_events.lock().unwrap().remove(&ws_key) {
                let _ = self.event_tx.send(pending.latest_event);
            }
            return;
        };

        let dirty_events = Arc::clone(&self.dirty_events);
        let event_tx = self.event_tx.clone();
        let stable_dur = Duration::from_secs(EVENT_DEBOUNCE_STABLE_SECS);
        let max_dur = Duration::from_secs(EVENT_DEBOUNCE_MAX_WAIT_SECS);

        handle.spawn(async move {
            loop {
                let next_deadline = {
                    let map = dirty_events.lock().unwrap();
                    match map.get(&ws_key) {
                        Some(entry) => {
                            let stable_at = entry.last_updated_at + stable_dur;
                            let max_at = entry.first_dirty_at + max_dur;
                            stable_at.min(max_at)
                        }
                        None => return,
                    }
                };

                tokio::time::sleep_until(tokio::time::Instant::from_std(next_deadline)).await;

                let flushed = {
                    let mut map = dirty_events.lock().unwrap();
                    let now = Instant::now();
                    let should_flush = match map.get(&ws_key) {
                        Some(entry) => {
                            now >= entry.last_updated_at + stable_dur
                                || now >= entry.first_dirty_at + max_dur
                        }
                        None => return,
                    };
                    if should_flush {
                        map.remove(&ws_key).map(|e| e.latest_event)
                    } else {
                        None
                    }
                };

                if let Some(ev) = flushed {
                    let _ = event_tx.send(ev);
                    return;
                }
            }
        });
    }

    pub fn subscribe_workspace_events(&self) -> tokio::sync::broadcast::Receiver<GqlWorkspaceEvent> {
        self.event_tx.subscribe()
    }

    pub fn count_users(&self) -> Result<i64, ServerError> {
        let mut conn = self.conn()?;
        db::count_users(&mut conn)
    }

    pub fn get_status_counts(&self) -> Result<(i64, i64, i64, i64), ServerError> {
        let mut conn = self.conn()?;
        db::get_status_counts(&mut conn)
    }

    pub fn list_all_workspaces_with_counts(&self) -> Result<Vec<(String, String, i64)>, ServerError> {
        let mut conn = self.conn()?;
        db::list_all_workspaces_with_counts(&mut conn)
    }

    pub fn resolve_cli_actor(&self, requested_user: Option<&str>) -> Result<(Uuid, String), String> {
        let mut conn = self.conn().map_err(|e| e.to_string())?;
        let user = db::find_cli_actor(&mut conn, requested_user).map_err(|e| e.to_string())?;
        match user {
            Some(u) => {
                let uid = Uuid::parse_str(&u.id).map_err(|e| e.to_string())?;
                Ok((uid, u.username))
            }
            None => {
                if let Some(req) = requested_user {
                    Err(format!("User '{req}' not found"))
                } else {
                    Err("No users found in database. Create an account first via web UI or 'nyd user add'.".into())
                }
            }
        }
    }

    pub fn resolve_cli_workspace(
        &self,
        actor_id: Uuid,
        requested_ws: Option<&str>,
    ) -> Result<(Uuid, String), String> {
        let mut conn = self.conn().map_err(|e| e.to_string())?;
        let ws = db::find_cli_workspace(&mut conn, &actor_id.to_string(), requested_ws)
            .map_err(|e| e.to_string())?;
        match ws {
            Some(w) => {
                let wid = Uuid::parse_str(&w.id).map_err(|e| e.to_string())?;
                Ok((wid, w.name))
            }
            None => {
                if let Some(req) = requested_ws {
                    Err(format!("Workspace '{req}' not found"))
                } else {
                    Err("No accessible workspace found for user.".into())
                }
            }
        }
    }

    pub fn resolve_task_id(&self, id_or_prefix: &str) -> Result<(Uuid, Uuid, String), String> {
        let mut conn = self.conn().map_err(|e| e.to_string())?;
        let matches = db::find_task_by_id_prefix(&mut conn, id_or_prefix)
            .map_err(|e| e.to_string())?;
        match matches.len() {
            0 => Err(format!("Task '{id_or_prefix}' not found")),
            1 => {
                let t = &matches[0];
                let tid = Uuid::parse_str(&t.id).map_err(|e| e.to_string())?;
                let wid = Uuid::parse_str(&t.workspace_id).map_err(|e| e.to_string())?;
                Ok((tid, wid, t.title.clone()))
            }
            _ => Err(format!("Prefix '{id_or_prefix}' is ambiguous (multiple tasks match)")),
        }
    }

    pub fn resolve_project_id(&self, id_or_prefix: &str) -> Result<(Uuid, Uuid, String), String> {
        let mut conn = self.conn().map_err(|e| e.to_string())?;
        let matches = db::find_project_by_id_prefix(&mut conn, id_or_prefix)
            .map_err(|e| e.to_string())?;
        match matches.len() {
            0 => Err(format!("Project '{id_or_prefix}' not found")),
            1 => {
                let p = &matches[0];
                let pid = Uuid::parse_str(&p.id).map_err(|e| e.to_string())?;
                let wid = Uuid::parse_str(&p.workspace_id).map_err(|e| e.to_string())?;
                Ok((pid, wid, p.name.clone()))
            }
            _ => Err(format!("Prefix '{id_or_prefix}' is ambiguous (multiple projects match)")),
        }
    }

    pub fn resolve_label_name(&self, ws_id: Uuid, label: &str) -> Result<String, String> {
        let mut conn = self.conn().map_err(|e| e.to_string())?;
        let labels = db::list_workspace_labels(&mut conn, &ws_id.to_string())
            .map_err(|e| e.to_string())?;
        let clean = label.trim().to_lowercase();
        for l in labels {
            if l.name.to_lowercase() == clean {
                return Ok(l.name);
            }
        }
        Ok(label.trim().to_string())
    }
}
