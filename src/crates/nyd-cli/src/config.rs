use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CliConfig {
    pub server_url: Option<String>,
    pub token: Option<String>,
    pub workspace_id: Option<String>,
    pub user_id: Option<String>,
    pub db_path: Option<String>,
}

impl CliConfig {
    pub fn config_path() -> PathBuf {
        if let Ok(p) = std::env::var("NYD_CONFIG") {
            return PathBuf::from(p);
        }
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("nyd")
            .join("config.toml")
    }

    pub fn default_db_path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from(".local/share"))
            .join("nyd")
            .join("nyd.db")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(cfg) = toml::from_str::<CliConfig>(&content) {
                    return cfg;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn normalize_server_url(raw: &str) -> String {
        let trimmed = raw.trim().trim_end_matches('/');
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            trimmed.to_string()
        } else {
            format!("https://{trimmed}")
        }
    }

    pub fn resolve_server_url(&self, flag: Option<&str>) -> Option<String> {
        flag.map(|s| s.to_string())
            .or_else(|| std::env::var("NYD_SERVER_URL").ok())
            .or_else(|| std::env::var("TASKDB_SERVER_URL").ok())
            .or_else(|| self.server_url.clone())
            .map(|s| Self::normalize_server_url(&s))
    }

    pub fn resolve_token(&self, flag: Option<&str>) -> Option<String> {
        flag.map(|s| s.to_string())
            .or_else(|| std::env::var("NYD_TOKEN").ok())
            .or_else(|| std::env::var("TASKDB_TOKEN").ok())
            .or_else(|| self.token.clone())
    }

    pub fn resolve_workspace_id(&self, flag: Option<&str>) -> String {
        flag.map(|s| s.to_string())
            .or_else(|| std::env::var("NYD_WORKSPACE_ID").ok())
            .or_else(|| std::env::var("TASKDB_WORKSPACE").ok())
            .or_else(|| self.workspace_id.clone())
            .unwrap_or_else(|| "00000000-0000-0000-0000-000000000001".to_string())
    }

    pub fn resolve_user_id(&self) -> String {
        std::env::var("NYD_USER_ID")
            .ok()
            .or_else(|| self.user_id.clone())
            .unwrap_or_else(|| "00000000-0000-0000-0000-000000000001".to_string())
    }

    pub fn resolve_db_path(&self, flag: Option<&str>) -> PathBuf {
        if let Some(p) = flag {
            return PathBuf::from(p);
        }
        if let Ok(p) = std::env::var("NYD_CLIENT_DB") {
            return PathBuf::from(p);
        }
        if let Some(ref p) = self.db_path {
            return PathBuf::from(p);
        }
        Self::default_db_path()
    }
}
