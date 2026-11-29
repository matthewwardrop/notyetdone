use chrono::Utc;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::db::{self, DbConn, TxGuard};
use crate::{
    AdminUserView,
    ApiTokenView, CreatedApiToken, GqlWorkspace, MeView, RegisteredUserResponse, ServerConfigView,
    ServerError, WorkspaceRole,
};

use super::ServerStore;
impl ServerStore {
    pub fn register_user(
        &self,
        username: &str,
        display_name: &str,
        email: Option<&str>,
        token_name: Option<&str>,
    ) -> Result<RegisteredUserResponse, ServerError> {
        self.register_user_internal(username, display_name, email, None, token_name, None)
    }

    pub fn register_user_with_password(
        &self,
        username: &str,
        display_name: &str,
        email: Option<&str>,
        password: Option<&str>,
        token_name: Option<&str>,
    ) -> Result<RegisteredUserResponse, ServerError> {
        self.register_user_internal(username, display_name, email, password, token_name, None)
    }

    pub fn admin_create_user(
        &self,
        actor_id: Uuid,
        username: &str,
        display_name: &str,
        email: Option<&str>,
        password: Option<&str>,
        token_name: Option<&str>,
        is_admin: bool,
    ) -> Result<RegisteredUserResponse, ServerError> {
        self.require_admin(actor_id)?;
        self.register_user_internal(
            username,
            display_name,
            email,
            password,
            token_name.or(Some("initial-admin-token")),
            Some(is_admin),
        )
    }

    pub fn register_user_internal(
        &self,
        username: &str,
        display_name: &str,
        email: Option<&str>,
        password: Option<&str>,
        token_name: Option<&str>,
        explicit_admin: Option<bool>,
    ) -> Result<RegisteredUserResponse, ServerError> {
        let username = username.trim();
        if username.is_empty() {
            return Err(ServerError::BadRequest("username cannot be empty".into()));
        }
        let display_name = if display_name.trim().is_empty() {
            username
        } else {
            display_name.trim()
        };

        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;

        let exists = db::get_user_by_username(&mut tx, username)?;
        if exists.is_some() {
            return Err(ServerError::BadRequest(format!("username '{username}' is already taken")));
        }

        let is_admin = match explicit_admin {
            Some(flag) => flag,
            None => {
                let user_count = db::count_users(&mut tx).unwrap_or(0);
                if user_count > 0 {
                    let allowed_str = db::get_config(&mut tx, "allow_registration")?;
                    let mut allowed = allowed_str
                        .map(|s| s == "1" || s.eq_ignore_ascii_case("true"))
                        .unwrap_or(true);
                    if let Ok(env_val) = std::env::var("NYD_ALLOW_REGISTRATION")
                        .or_else(|_| std::env::var("TASKDB_ALLOW_REGISTRATION"))
                    {
                        if env_val == "0" || env_val.eq_ignore_ascii_case("false") {
                            allowed = false;
                        }
                    }
                    if !allowed {
                        return Err(ServerError::Forbidden(
                            "User self-registration is disabled on this server".into(),
                        ));
                    }
                }
                user_count == 0
            }
        };

        let pwd_hash = password.filter(|p| !p.trim().is_empty()).map(|p| {
            let salt = Uuid::new_v4().simple().to_string();
            hash_password(p.trim(), &salt)
        });

        let user_id = Uuid::new_v4();
        let legacy_ws_exists = is_admin
            && db::get_workspace(&mut tx, "00000000-0000-0000-0000-000000000001")?.is_some();

        let (ws_id, ws_name) = if legacy_ws_exists {
            let wid = Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap();
            let wname = format!("{display_name}'s Workspace");
            db::update_workspace_name(&mut tx, &wid.to_string(), &wname)?;
            (wid, wname)
        } else {
            let wid = Uuid::new_v4();
            let wname = format!("{display_name}'s Workspace");
            db::insert_workspace(&mut tx, &db::WorkspaceRow {
                id: wid.to_string(),
                name: wname.clone(),
                current_seq: 0,
            })?;
            (wid, wname)
        };
        let now = Utc::now().to_rfc3339();

        db::set_member_role(
            &mut tx,
            &ws_id.to_string(),
            &user_id.to_string(),
            WorkspaceRole::Owner.as_str(),
        )?;

        db::insert_user(&mut tx, &db::UserRow {
            id: user_id.to_string(),
            username: username.to_string(),
            display_name: display_name.to_string(),
            email: email.map(|s| s.to_string()),
            password_hash: pwd_hash,
            default_workspace_id: ws_id.to_string(),
            created_at: now.clone(),
            is_admin: if is_admin { 1 } else { 0 },
            is_active: 1,
        })?;

        let created_tok = insert_api_token_tx(&mut tx, user_id, token_name.unwrap_or("default"), &now)?;
        tx.commit()?;

        Ok(RegisteredUserResponse {
            user: MeView {
                id: user_id.to_string(),
                username: username.to_string(),
                display_name: display_name.to_string(),
                email: email.map(|s| s.to_string()),
                default_workspace_id: ws_id.to_string(),
                created_at: now,
                is_admin,
                is_active: true,
            },
            default_workspace: GqlWorkspace {
                id: ws_id.to_string(),
                name: ws_name,
            },
            api_token: created_tok.api_token,
        })
    }

    pub fn login_user(
        &self,
        username: &str,
        password: &str,
        token_name: Option<&str>,
    ) -> Result<RegisteredUserResponse, ServerError> {
        let mut conn = self.conn()?;
        let user = match db::get_user_by_username(&mut conn, username)? {
            Some(u) => u,
            None => return Err(ServerError::Unauthorized("invalid username or password".into())),
        };

        if user.is_active == 0 {
            return Err(ServerError::Unauthorized("user account is deactivated".into()));
        }

        if let Some(stored_pwd) = &user.password_hash {
            if !verify_password(password, stored_pwd) {
                return Err(ServerError::Unauthorized("invalid username or password".into()));
            }
        } else if !password.is_empty() {
            return Err(ServerError::Unauthorized("invalid username or password".into()));
        }

        let user_id = Uuid::parse_str(&user.id).map_err(|e| ServerError::BadRequest(e.to_string()))?;
        let ws_id = Uuid::parse_str(&user.default_workspace_id)
            .map_err(|e| ServerError::BadRequest(e.to_string()))?;

        let mut tx = TxGuard::new(&mut conn)?;
        let now = Utc::now().to_rfc3339();
        let tok_name = token_name.unwrap_or("web-login");
        let created_tok = insert_api_token_tx(&mut tx, user_id, tok_name, &now)?;
        let ws_name = db::get_workspace(&mut tx, &user.default_workspace_id)?
            .map(|w| w.name)
            .unwrap_or_else(|| format!("{}'s Workspace", user.display_name));
        tx.commit()?;

        Ok(RegisteredUserResponse {
            user: MeView {
                id: user.id,
                username: user.username,
                display_name: user.display_name,
                email: user.email,
                default_workspace_id: user.default_workspace_id,
                created_at: user.created_at,
                is_admin: user.is_admin != 0,
                is_active: true,
            },
            default_workspace: GqlWorkspace {
                id: ws_id.to_string(),
                name: ws_name,
            },
            api_token: created_tok.api_token,
        })
    }

    pub fn is_user_active(&self, user_id: Uuid) -> Result<bool, ServerError> {
        let mut conn = self.conn()?;
        match db::get_user_by_id(&mut conn, &user_id.to_string())? {
            Some(u) => Ok(u.is_active != 0),
            None => Ok(true),
        }
    }

    pub fn is_admin(&self, user_id: Uuid) -> Result<bool, ServerError> {
        let mut conn = self.conn()?;
        match db::get_user_by_id(&mut conn, &user_id.to_string())? {
            Some(u) => Ok(u.is_admin != 0),
            None => Ok(false),
        }
    }

    pub fn require_admin(&self, user_id: Uuid) -> Result<(), ServerError> {
        if !self.is_admin(user_id)? {
            return Err(ServerError::Forbidden(
                "Administrator privilege required".into(),
            ));
        }
        Ok(())
    }

    pub fn list_all_users(&self, actor_id: Uuid) -> Result<Vec<AdminUserView>, ServerError> {
        self.require_admin(actor_id)?;
        let mut conn = self.conn()?;
        let rows = db::list_all_users(&mut conn)?;
        let mut out = Vec::with_capacity(rows.len());
        for u in rows {
            let token_count = db::count_active_tokens_for_user(&mut conn, &u.id)?;
            let workspace_count = db::count_workspaces_for_user(&mut conn, &u.id)?;
            out.push(AdminUserView {
                id: u.id,
                username: u.username,
                display_name: u.display_name,
                email: u.email,
                default_workspace_id: u.default_workspace_id,
                created_at: u.created_at,
                is_admin: u.is_admin != 0,
                is_active: u.is_active != 0,
                token_count: token_count as usize,
                workspace_count: workspace_count as usize,
            });
        }
        Ok(out)
    }

    pub fn admin_update_user(
        &self,
        actor_id: Uuid,
        target_user_id: Uuid,
        display_name: Option<String>,
        email: Option<String>,
        is_admin: Option<bool>,
        is_active: Option<bool>,
        password: Option<String>,
    ) -> Result<AdminUserView, ServerError> {
        self.require_admin(actor_id)?;
        let mut conn = self.conn()?;

        let mut user = db::get_user_by_id(&mut conn, &target_user_id.to_string())?
            .ok_or_else(|| ServerError::NotFound(target_user_id.to_string()))?;

        let curr_admin = user.is_admin != 0;
        let curr_active = user.is_active != 0;
        let will_be_admin = is_admin.unwrap_or(curr_admin);
        let will_be_active = is_active.unwrap_or(curr_active);

        if curr_admin && (!will_be_admin || !will_be_active) {
            let other_admins = db::count_other_active_admins(&mut conn, &target_user_id.to_string())?;
            if other_admins == 0 {
                return Err(ServerError::BadRequest(
                    "cannot demote or deactivate the only active admin".into(),
                ));
            }
        }

        let mut tx = TxGuard::new(&mut conn)?;

        if let Some(ref dname) = display_name {
            let d = dname.trim();
            if !d.is_empty() {
                db::update_user_fields(&mut tx, &user.id, Some(d), None, None, None)?;
                user.display_name = d.to_string();
            }
        }

        if let Some(ref email_opt) = email {
            let email_str = if email_opt.trim().is_empty() {
                None
            } else {
                Some(email_opt.trim())
            };
            db::update_user_fields(&mut tx, &user.id, None, Some(email_str), None, None)?;
            user.email = email_str.map(|s| s.to_string());
        }

        if let Some(admin_flag) = is_admin {
            db::update_user_fields(&mut tx, &user.id, None, None, Some(admin_flag), None)?;
            user.is_admin = if admin_flag { 1 } else { 0 };
        }

        if let Some(active_flag) = is_active {
            db::update_user_fields(&mut tx, &user.id, None, None, None, Some(active_flag))?;
            user.is_active = if active_flag { 1 } else { 0 };
        }

        if let Some(ref pwd) = password {
            let pwd_clean = pwd.trim();
            if !pwd_clean.is_empty() {
                if pwd_clean.len() < 6 {
                    return Err(ServerError::BadRequest(
                        "new password must be at least 6 characters".into(),
                    ));
                }
                let salt = Uuid::new_v4().simple().to_string();
                let hashed = hash_password(pwd_clean, &salt);
                db::set_user_password(&mut tx, &user.id, Some(&hashed))?;
                user.password_hash = Some(hashed);
            }
        }

        tx.commit()?;

        let token_count = db::count_active_tokens_for_user(&mut conn, &user.id)?;
        let workspace_count = db::count_workspaces_for_user(&mut conn, &user.id)?;

        Ok(AdminUserView {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            email: user.email,
            default_workspace_id: user.default_workspace_id,
            created_at: user.created_at,
            is_admin: user.is_admin != 0,
            is_active: user.is_active != 0,
            token_count: token_count as usize,
            workspace_count: workspace_count as usize,
        })
    }

    pub fn change_user_password(
        &self,
        actor_id: Uuid,
        current_password: Option<&str>,
        new_password: &str,
    ) -> Result<(), ServerError> {
        let new_password = new_password.trim();
        if new_password.len() < 6 {
            return Err(ServerError::BadRequest(
                "new password must be at least 6 characters".into(),
            ));
        }

        let mut conn = self.conn()?;
        let user = db::get_user_by_id(&mut conn, &actor_id.to_string())?
            .ok_or_else(|| ServerError::NotFound(actor_id.to_string()))?;

        if let Some(stored_pwd) = &user.password_hash {
            match current_password {
                Some(pwd) if verify_password(pwd, stored_pwd) => {}
                _ => return Err(ServerError::Unauthorized("incorrect current password".into())),
            }
        } else if let Some(pwd) = current_password {
            if !pwd.is_empty() {
                return Err(ServerError::Unauthorized("incorrect current password".into()));
            }
        }

        let salt = Uuid::new_v4().simple().to_string();
        let hashed = hash_password(new_password, &salt);
        db::set_user_password(&mut conn, &actor_id.to_string(), Some(&hashed))?;
        Ok(())
    }

    pub fn admin_set_user_password(
        &self,
        actor_id: Uuid,
        target_user_id: Uuid,
        new_password: &str,
    ) -> Result<(), ServerError> {
        self.require_admin(actor_id)?;
        let new_password = new_password.trim();
        if new_password.len() < 6 {
            return Err(ServerError::BadRequest(
                "new password must be at least 6 characters".into(),
            ));
        }

        let mut conn = self.conn()?;
        let _ = db::get_user_by_id(&mut conn, &target_user_id.to_string())?
            .ok_or_else(|| ServerError::NotFound(target_user_id.to_string()))?;

        let salt = Uuid::new_v4().simple().to_string();
        let hashed = hash_password(new_password, &salt);
        db::set_user_password(&mut conn, &target_user_id.to_string(), Some(&hashed))?;
        Ok(())
    }

    pub fn is_registration_allowed(&self) -> Result<bool, ServerError> {
        let mut conn = self.conn()?;
        let allowed_str = db::get_config(&mut conn, "allow_registration")?;
        let mut allowed = allowed_str
            .map(|s| s == "1" || s.eq_ignore_ascii_case("true"))
            .unwrap_or(true);
        if let Ok(env_val) = std::env::var("NYD_ALLOW_REGISTRATION")
            .or_else(|_| std::env::var("TASKDB_ALLOW_REGISTRATION"))
        {
            if env_val == "0" || env_val.eq_ignore_ascii_case("false") {
                allowed = false;
            }
        }
        Ok(allowed)
    }

    pub fn set_registration_allowed(
        &self,
        actor_id: Uuid,
        allowed: bool,
    ) -> Result<ServerConfigView, ServerError> {
        self.require_admin(actor_id)?;
        let mut conn = self.conn()?;
        let val_str = if allowed { "1" } else { "0" };
        db::set_config(&mut conn, "allow_registration", val_str)?;
        Ok(ServerConfigView {
            allow_registration: allowed,
        })
    }

    pub fn get_admin_config(&self, actor_id: Uuid) -> Result<ServerConfigView, ServerError> {
        self.require_admin(actor_id)?;
        let allow = self.is_registration_allowed()?;
        Ok(ServerConfigView {
            allow_registration: allow,
        })
    }

    pub fn admin_delete_user(&self, actor_id: Uuid, target_user_id: Uuid) -> Result<(), ServerError> {
        self.require_admin(actor_id)?;
        if actor_id == target_user_id {
            return Err(ServerError::BadRequest(
                "cannot delete your own account".into(),
            ));
        }
        let mut conn = self.conn()?;
        let _ = db::get_user_by_id(&mut conn, &target_user_id.to_string())?
            .ok_or_else(|| ServerError::NotFound(target_user_id.to_string()))?;
        db::delete_user(&mut conn, &target_user_id.to_string())?;
        Ok(())
    }

    pub fn admin_create_token_for_user(
        &self,
        actor_id: Uuid,
        target_user_id: Uuid,
        name: Option<&str>,
    ) -> Result<CreatedApiToken, ServerError> {
        self.require_admin(actor_id)?;
        let mut conn = self.conn()?;
        let _ = db::get_user_by_id(&mut conn, &target_user_id.to_string())?
            .ok_or_else(|| ServerError::NotFound(target_user_id.to_string()))?;
        let now = Utc::now().to_rfc3339();
        let token_name = name.unwrap_or("default");
        insert_api_token_tx(&mut conn, target_user_id, token_name, &now)
    }

    pub fn create_api_token(&self, user_id: Uuid, name: &str) -> Result<CreatedApiToken, ServerError> {
        let now = Utc::now().to_rfc3339();
        let mut conn = self.conn()?;
        insert_api_token_tx(&mut conn, user_id, name, &now)
    }

    pub fn list_api_tokens(&self, user_id: Uuid) -> Result<Vec<ApiTokenView>, ServerError> {
        let mut conn = self.conn()?;
        let rows = db::list_api_tokens(&mut conn, &user_id.to_string())?;
        Ok(rows
            .into_iter()
            .map(|r| ApiTokenView {
                token_prefix: r.token_prefix,
                name: r.name,
                created_at: r.created_at,
            })
            .collect())
    }

    pub fn authenticate_token(&self, raw_token: &str) -> Result<Uuid, ServerError> {
        let token_hash = hash_api_token(raw_token.trim());
        let mut conn = self.conn()?;
        let row = db::authenticate_token_hash(&mut conn, &token_hash)?;
        match row {
            Some((_, 0)) => Err(ServerError::Unauthorized("user account is deactivated".into())),
            Some((uid, _)) => Uuid::parse_str(&uid).map_err(|e| ServerError::Unauthorized(e.to_string())),
            None => Err(ServerError::Unauthorized("invalid or revoked bearer token".into())),
        }
    }

    pub fn get_me(&self, actor_id: Uuid) -> Result<MeView, ServerError> {
        let mut conn = self.conn()?;
        let u = db::get_user_by_id(&mut conn, &actor_id.to_string())?
            .ok_or_else(|| ServerError::NotFound(actor_id.to_string()))?;
        Ok(MeView {
            id: u.id,
            username: u.username,
            display_name: u.display_name,
            email: u.email,
            default_workspace_id: u.default_workspace_id,
            created_at: u.created_at,
            is_admin: u.is_admin != 0,
            is_active: u.is_active != 0,
        })
    }

}

pub fn hash_password(password: &str, salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(password.as_bytes());
    format!("{}:{}", salt, hex::encode(hasher.finalize()))
}

pub fn verify_password(password: &str, stored_hash: &str) -> bool {
    let parts: Vec<&str> = stored_hash.split(':').collect();
    if parts.len() != 2 {
        return false;
    }
    let salt = parts[0];
    let computed = hash_password(password, salt);
    computed == stored_hash
}

pub fn hash_api_token(raw_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw_token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn insert_api_token_tx(
    conn: &mut DbConn,
    user_id: Uuid,
    name: &str,
    now_iso: &str,
) -> Result<CreatedApiToken, ServerError> {
    let random_part = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let raw_token = format!("tdb_{}", &random_part[..32]);
    let prefix = raw_token[..12].to_string();
    let token_hash = hash_api_token(&raw_token);

    db::insert_api_token(conn, &db::ApiTokenRow {
        token_hash,
        token_prefix: prefix.clone(),
        user_id: user_id.to_string(),
        name: name.to_string(),
        created_at: now_iso.to_string(),
        revoked_at: None,
    })?;

    Ok(CreatedApiToken {
        api_token: raw_token,
        token_prefix: prefix,
        name: name.to_string(),
        created_at: now_iso.to_string(),
    })
}

pub fn is_admin_tx(conn: &mut DbConn, user_id: Uuid) -> bool {
    db::get_user_by_id(conn, &user_id.to_string())
        .map(|u| u.map(|row| row.is_admin != 0).unwrap_or(false))
        .unwrap_or(false)
}

