use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectView {
    pub id: String,
    pub workspace_id: String,
    pub raw_parent_id: Option<String>,
    pub effective_parent_id: Option<String>,
    pub has_cycle_conflict: bool,
    pub name: String,
    pub description: String,
    pub status: String,
    pub priority: Option<i16>,
    pub sort_key: String,
    pub tags: Vec<String>,
    pub foreign_sync_ids: BTreeMap<String, serde_json::Value>,
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskDueView {
    pub date: String,
    pub datetime: Option<String>,
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskDeadlineView {
    pub date: String,
    pub lang: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskDurationView {
    pub amount: u32,
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskView {
    pub id: String,
    pub workspace_id: String,
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub parent_task_id: Option<String>,
    pub title: String,
    pub description: String,
    pub status: String,
    pub is_completed: bool,
    pub priority: Option<i16>,
    pub sort_key: String,
    pub day_order: Option<i32>,
    pub is_collapsed: bool,
    pub creator_id: Option<String>,
    pub assignee_id: Option<String>,
    pub assigner_id: Option<String>,
    pub completed_by_id: Option<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub due: Option<TaskDueView>,
    pub recurrence: Option<crate::recurrence::RecurrenceRule>,
    pub deadline: Option<TaskDeadlineView>,
    pub duration: Option<TaskDurationView>,
    pub completed_at: Option<String>,
    pub tags: Vec<String>,
    pub labels: Vec<String>,
    pub assignees: Vec<String>,
    pub foreign_sync_ids: BTreeMap<String, serde_json::Value>,
    pub url: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateTaskInput {
    pub workspace_id: String,
    pub task_id: String,
    pub title: Option<String>,
    /// Whole-string Markdown update; automatically converted to character-level Automerge splices via `update_text`.
    pub description: Option<String>,
    pub project_id: Option<String>,
    pub clear_project: bool,
    pub section_id: Option<String>,
    pub clear_section: bool,
    pub status: Option<String>,
    pub is_completed: Option<bool>,
    pub priority: Option<i16>,
    pub day_order: Option<i32>,
    pub is_collapsed: Option<bool>,
    pub assignee_id: Option<String>,
    pub assigner_id: Option<String>,
    pub sort_key: Option<String>,
    pub due_date: Option<String>,
    pub due: Option<TaskDueView>,
    pub recurrence: Option<crate::recurrence::RecurrenceRule>,
    pub clear_recurrence: bool,
    pub deadline: Option<TaskDeadlineView>,
    pub duration: Option<TaskDurationView>,
    pub url: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub add_tags: Vec<String>,
    pub remove_tags: Vec<String>,
    pub add_labels: Vec<String>,
    pub remove_labels: Vec<String>,
    pub add_assignees: Vec<String>,
    pub remove_assignees: Vec<String>,
    pub foreign_sync_ids: Option<BTreeMap<String, serde_json::Value>>,
    pub set_foreign_sync_id: Option<(String, serde_json::Value)>,
    pub remove_foreign_sync_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreateProjectInput {
    pub workspace_id: String,
    pub name: String,
    pub description: String,
    pub parent_project_id: Option<String>,
    pub foreign_sync_ids: BTreeMap<String, serde_json::Value>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateProjectInput {
    pub workspace_id: String,
    pub project_id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub parent_project_id: Option<String>,
    pub clear_parent_project: bool,
    pub status: Option<String>,
    pub priority: Option<i16>,
    pub sort_key: Option<String>,
    pub foreign_sync_ids: Option<BTreeMap<String, serde_json::Value>>,
    pub set_foreign_sync_id: Option<(String, serde_json::Value)>,
    pub remove_foreign_sync_id: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreateTaskInput {
    pub workspace_id: String,
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub parent_task_id: Option<String>,
    pub title: String,
    pub description: String,
    pub priority: Option<i16>,
    pub due_date: Option<String>,
    pub due: Option<TaskDueView>,
    pub recurrence: Option<crate::recurrence::RecurrenceRule>,
    pub deadline: Option<TaskDeadlineView>,
    pub duration: Option<TaskDurationView>,
    pub labels: Vec<String>,
    pub assignee_id: Option<String>,
    pub foreign_sync_ids: BTreeMap<String, serde_json::Value>,
    pub url: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

/// Abstract storage interface for importers and synchronization adapters.
/// Implemented by both client-side `NydClient` and server-side `ServerStore`.
pub trait SyncEntityStore: Send + Sync {
    fn find_by_foreign_id(
        &self,
        workspace_id: &str,
        entity_type: &str,
        service: &str,
        foreign_id: &str,
    ) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>>;

    fn create_project(&self, input: CreateProjectInput) -> Result<ProjectView, Box<dyn std::error::Error + Send + Sync>>;
    fn update_project(&self, input: UpdateProjectInput) -> Result<ProjectView, Box<dyn std::error::Error + Send + Sync>>;
    fn create_task(&self, input: CreateTaskInput) -> Result<TaskView, Box<dyn std::error::Error + Send + Sync>>;
    fn update_task(&self, input: UpdateTaskInput) -> Result<TaskView, Box<dyn std::error::Error + Send + Sync>>;
    fn list_projects(&self, workspace_id: &str) -> Result<Vec<ProjectView>, Box<dyn std::error::Error + Send + Sync>>;
    fn query_tasks(
        &self,
        workspace_id: &str,
        project_id: Option<&str>,
        include_completed: bool,
    ) -> Result<Vec<TaskView>, Box<dyn std::error::Error + Send + Sync>>;

    fn upsert_label(
        &self,
        _workspace_id: &str,
        _name: &str,
        _color: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }

    fn upsert_saved_filter(
        &self,
        _workspace_id: &str,
        _name: &str,
        _query: &str,
        _color: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }

    fn begin_batch(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }

    fn commit_batch(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }

    fn rollback_batch(&self) {}
}
