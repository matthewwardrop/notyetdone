pub mod automerge;
pub mod project;
pub mod task;
pub mod types;

pub use automerge::inspect_document_metadata;
pub use project::{ProjectDocument, ProjectState};
pub use task::{TaskDocument, TaskState};
pub use types::{
    extract_primary_foreign_id, CURRENT_SCHEMA_VERSION, DeletionRecord, DurationUnit, EntityType, ProjectStatus,
    TaskCompletionResult, TaskDeadline, TaskDue, TaskDuration, TaskStatus,
};
