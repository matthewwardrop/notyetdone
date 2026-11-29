use axum::{http::StatusCode, response::IntoResponse, Json};
use nyd_core::SyncError;
use thiserror::Error;


#[derive(Debug, Error)]
pub enum ServerError {
    #[error("Database error: {0}")]
    Database(String),
    #[error("Core CRDT error: {0}")]
    Core(#[from] nyd_core::CoreError),
    #[error("Sync error: {0}")]
    Sync(#[from] SyncError),
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    #[error("Forbidden: {0}")]
    Forbidden(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Bad request: {0}")]
    BadRequest(String),
}

impl From<rusqlite::Error> for ServerError {
    fn from(e: rusqlite::Error) -> Self {
        ServerError::Database(e.to_string())
    }
}

impl From<diesel::result::Error> for ServerError {
    fn from(e: diesel::result::Error) -> Self {
        match e {
            diesel::result::Error::NotFound => ServerError::NotFound("Not found".into()),
            _ => ServerError::Database(e.to_string()),
        }
    }
}

impl From<diesel::r2d2::PoolError> for ServerError {
    fn from(e: diesel::r2d2::PoolError) -> Self {
        ServerError::Database(e.to_string())
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> axum::response::Response {
        let status = match &self {
            ServerError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            ServerError::Forbidden(_) => StatusCode::FORBIDDEN,
            ServerError::NotFound(_) => StatusCode::NOT_FOUND,
            ServerError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ServerError::Sync(SyncError::Unauthorized(_)) => StatusCode::FORBIDDEN,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(serde_json::json!({ "error": self.to_string() }))).into_response()
    }
}

