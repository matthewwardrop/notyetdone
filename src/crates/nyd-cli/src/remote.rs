use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthResponse {
    pub user: AuthUser,
    pub default_workspace: AuthWorkspace,
    pub api_token: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub email: Option<String>,
    pub is_admin: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthWorkspace {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemoteWorkspace {
    pub id: String,
    pub name: String,
    pub role: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemoteMember {
    pub user_id: String,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub role: String,
}

pub struct RemoteClient {
    client: reqwest::Client,
    base_url: String,
    token: Option<String>,
}

impl RemoteClient {
    pub fn new(server_url: &str, token: Option<&str>) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: server_url.trim_end_matches('/').to_string(),
            token: token.map(|t| t.to_string()),
        }
    }

    fn auth_headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        if let Some(ref tok) = self.token {
            if let Ok(val) = HeaderValue::from_str(&format!("Bearer {tok}")) {
                headers.insert(AUTHORIZATION, val);
            }
        }
        headers
    }

    pub async fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<AuthResponse, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/auth/login", self.base_url);
        let resp = self
            .client
            .post(&url)
            .json(&serde_json::json!({
                "username": username,
                "password": password,
                "token_name": "nyd-cli"
            }))
            .send()
            .await?;

        if !resp.status().is_success() {
            let err_text = resp.text().await?;
            return Err(format!("Login failed: {err_text}").into());
        }
        Ok(resp.json::<AuthResponse>().await?)
    }

    pub async fn login_with_token(
        &self,
        token: &str,
    ) -> Result<AuthResponse, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/auth/login", self.base_url);
        let resp = self
            .client
            .post(&url)
            .json(&serde_json::json!({
                "token": token,
            }))
            .send()
            .await?;

        if !resp.status().is_success() {
            let err_text = resp.text().await?;
            return Err(format!("Login failed: {err_text}").into());
        }
        Ok(resp.json::<AuthResponse>().await?)
    }

    pub async fn register(
        &self,
        username: &str,
        password: &str,
        display_name: Option<&str>,
        email: Option<&str>,
    ) -> Result<AuthResponse, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/auth/register", self.base_url);
        let resp = self
            .client
            .post(&url)
            .json(&serde_json::json!({
                "username": username,
                "password": password,
                "display_name": display_name,
                "email": email,
                "token_name": "nyd-cli"
            }))
            .send()
            .await?;

        if !resp.status().is_success() {
            let err_text = resp.text().await?;
            return Err(format!("Registration failed: {err_text}").into());
        }
        Ok(resp.json::<AuthResponse>().await?)
    }

    pub async fn list_workspaces(&self) -> Result<Vec<RemoteWorkspace>, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/workspaces", self.base_url);
        let resp = self
            .client
            .get(&url)
            .headers(self.auth_headers())
            .send()
            .await?;

        if !resp.status().is_success() {
            let err_text = resp.text().await?;
            return Err(format!("Failed to list workspaces: {err_text}").into());
        }
        Ok(resp.json::<Vec<RemoteWorkspace>>().await?)
    }

    pub async fn create_workspace(&self, name: &str) -> Result<RemoteWorkspace, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/workspaces", self.base_url);
        let resp = self
            .client
            .post(&url)
            .headers(self.auth_headers())
            .json(&serde_json::json!({ "name": name }))
            .send()
            .await?;

        if !resp.status().is_success() {
            let err_text = resp.text().await?;
            return Err(format!("Failed to create workspace: {err_text}").into());
        }
        Ok(resp.json::<RemoteWorkspace>().await?)
    }

    pub async fn list_members(&self, ws_id: &str) -> Result<Vec<RemoteMember>, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/workspaces/{ws_id}/members", self.base_url);
        let resp = self
            .client
            .get(&url)
            .headers(self.auth_headers())
            .send()
            .await?;

        if !resp.status().is_success() {
            let err_text = resp.text().await?;
            return Err(format!("Failed to list workspace members: {err_text}").into());
        }
        Ok(resp.json::<Vec<RemoteMember>>().await?)
    }

    pub async fn invite_member(
        &self,
        ws_id: &str,
        username_or_email: &str,
        role: &str,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let url = format!("{}/v1/workspaces/{ws_id}/members", self.base_url);
        let resp = self
            .client
            .post(&url)
            .headers(self.auth_headers())
            .json(&serde_json::json!({
                "username_or_email": username_or_email,
                "role": role,
            }))
            .send()
            .await?;

        if !resp.status().is_success() {
            let err_text = resp.text().await?;
            return Err(format!("Failed to invite workspace member: {err_text}").into());
        }
        Ok(resp.json::<serde_json::Value>().await?)
    }
}
