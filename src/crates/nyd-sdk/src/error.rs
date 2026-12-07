use thiserror::Error;

#[derive(Debug, Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum SdkError {
    #[error("Database error: {0}")]
    Database(String),
    #[error("Core CRDT error: {0}")]
    Core(String),
    #[error("Sync error: {0}")]
    Sync(String),
    #[error("Invalid UUID: {0}")]
    InvalidUuid(String),
    #[error("Entity not found: {0}")]
    NotFound(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

impl From<rusqlite::Error> for SdkError {
    fn from(e: rusqlite::Error) -> Self {
        SdkError::Database(e.to_string())
    }
}

impl From<nyd_core::CoreError> for SdkError {
    fn from(e: nyd_core::CoreError) -> Self {
        SdkError::Core(e.to_string())
    }
}

impl From<nyd_core::SyncError> for SdkError {
    fn from(e: nyd_core::SyncError) -> Self {
        SdkError::Sync(e.to_string())
    }
}

impl From<nyd_core::FilterError> for SdkError {
    fn from(e: nyd_core::FilterError) -> Self {
        SdkError::InvalidInput(e.to_string())
    }
}
