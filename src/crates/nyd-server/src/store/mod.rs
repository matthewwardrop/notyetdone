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

use uuid::Uuid;

use crate::db::{self, DbConn, DbPool};
use crate::{
    GqlWorkspaceEvent,
    ServerError,
};

pub struct ServerStore {
    pool: DbPool,
    event_tx: tokio::sync::broadcast::Sender<GqlWorkspaceEvent>,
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
        Ok(Self { pool, event_tx })
    }

    pub fn open_in_memory() -> Result<Self, ServerError> {
        Self::open(":memory:")
    }

    pub fn broadcast_workspace_event(&self, event: GqlWorkspaceEvent) {
        let _ = self.event_tx.send(event);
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
