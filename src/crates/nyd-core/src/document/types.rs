use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::task::TaskDocument;
use crate::CoreError;

pub const CURRENT_SCHEMA_VERSION: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityType {
    Project,
    Task,
    Tag,
    Comment,
}

impl EntityType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntityType::Project => "Project",
            EntityType::Task => "Task",
            EntityType::Tag => "Tag",
            EntityType::Comment => "Comment",
        }
    }

    pub fn parse(s: &str) -> Result<Self, CoreError> {
        match s {
            "Project" => Ok(EntityType::Project),
            "Task" => Ok(EntityType::Task),
            "Tag" => Ok(EntityType::Tag),
            "Comment" => Ok(EntityType::Comment),
            other => Err(CoreError::SchemaError(format!(
                "unknown entity_type: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Blocked,
    Done,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Todo => "Todo",
            TaskStatus::InProgress => "InProgress",
            TaskStatus::Blocked => "Blocked",
            TaskStatus::Done => "Done",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "InProgress" => TaskStatus::InProgress,
            "Blocked" => TaskStatus::Blocked,
            "Done" => TaskStatus::Done,
            _ => TaskStatus::Todo,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectStatus {
    Active,
    Planned,
    OnHold,
    Completed,
    Archived,
}

impl ProjectStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProjectStatus::Active => "Active",
            ProjectStatus::Planned => "Planned",
            ProjectStatus::OnHold => "OnHold",
            ProjectStatus::Completed => "Completed",
            ProjectStatus::Archived => "Archived",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "Planned" => ProjectStatus::Planned,
            "OnHold" => ProjectStatus::OnHold,
            "Completed" => ProjectStatus::Completed,
            "Archived" => ProjectStatus::Archived,
            _ => ProjectStatus::Active,
        }
    }
}

/// Structured `due` schedule object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskDue {
    /// Specific date in `YYYY-MM-DD` format (or RFC-3339).
    pub date: String,
    /// Full date and time in UTC (RFC-3339 format) if an exact time was set.
    pub datetime: Option<String>,
    /// User's IANA timezone string if a specific time is attached.
    pub timezone: Option<String>,
    /// Human-readable string used to parse the due date (e.g., `"every Monday"`, `"tomorrow"`).
    pub string: Option<String>,
    /// Two-letter language code for parsing `string` (e.g., `"en"`).
    pub lang: Option<String>,
    /// Whether the task repeats on completion.
    pub is_recurring: bool,
}

/// Result of completing a task.
#[derive(Debug, Clone)]
pub enum TaskCompletionResult {
    /// Non-recurring task marked completed.
    Completed,
    /// Recurring task rescheduled in-place to next occurrence.
    Rescheduled {
        next_due: TaskDue,
        next_deadline: Option<TaskDeadline>,
        completed_copy: Option<Box<TaskDocument>>,
    },
}

/// Structured `deadline` cutoff date object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskDeadline {
    /// Hard cutoff date in `YYYY-MM-DD` format.
    pub date: String,
    /// Optional two-letter language code (e.g., `"en"`).
    pub lang: Option<String>,
}

/// Unit of time for a `duration` estimate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DurationUnit {
    #[serde(rename = "minute")]
    Minute,
    #[serde(rename = "day")]
    Day,
}

impl DurationUnit {
    pub fn as_str(&self) -> &'static str {
        match self {
            DurationUnit::Minute => "minute",
            DurationUnit::Day => "day",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "day" | "Day" => DurationUnit::Day,
            _ => DurationUnit::Minute,
        }
    }
}

/// Estimated `duration` (`{ amount, unit }`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskDuration {
    /// Positive integer greater than zero.
    pub amount: u32,
    /// Unit of time (`"minute"` or `"day"`).
    pub unit: DurationUnit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletionRecord {
    pub deletion_id: Uuid,
    pub deleted_by: Uuid,
    pub deleted_at: String,
    pub reason: Option<String>,
}

/// Extracts the primary remote sync ID from a foreign sync value according to the convention:
/// - If the value is a string or number, that string/number representation is the primary ID.
/// - If the value is a JSON object, it checks for an `"id"` field (string or number).
/// - Otherwise returns `None`.
pub fn extract_primary_foreign_id(val: &serde_json::Value) -> Option<String> {
    match val {
        serde_json::Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::Object(map) => map.get("id").and_then(|id_val| match id_val {
            serde_json::Value::String(s) => {
                let trimmed = s.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed.to_string())
                }
            }
            serde_json::Value::Number(n) => Some(n.to_string()),
            _ => None,
        }),
        _ => None,
    }
}

