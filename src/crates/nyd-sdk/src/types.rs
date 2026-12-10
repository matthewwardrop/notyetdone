use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, uniffi::Record)]
pub struct ImportMappingEntry {
    pub entity_type: String,
    pub external_id: String,
    pub nyd_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, uniffi::Record)]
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
    pub foreign_sync_ids: HashMap<String, String>,
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, uniffi::Record)]
pub struct TaskDueView {
    pub date: String,
    pub datetime: Option<String>,
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, uniffi::Record)]
pub struct TaskDeadlineView {
    pub date: String,
    pub lang: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, uniffi::Record)]
pub struct TaskDurationView {
    pub amount: u32,
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, uniffi::Record)]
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
    pub recurrence: Option<String>,
    pub deadline: Option<TaskDeadlineView>,
    pub duration: Option<TaskDurationView>,
    pub completed_at: Option<String>,
    pub tags: Vec<String>,
    pub labels: Vec<String>,
    pub assignees: Vec<String>,
    pub foreign_sync_ids: HashMap<String, String>,
    pub url: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted: bool,
}

impl From<nyd_core::ProjectView> for ProjectView {
    fn from(v: nyd_core::ProjectView) -> Self {
        let foreign_sync_ids = v
            .foreign_sync_ids
            .into_iter()
            .map(|(k, val)| {
                let s = match val {
                    serde_json::Value::String(s) => s,
                    other => serde_json::to_string(&other).unwrap_or_default(),
                };
                (k, s)
            })
            .collect();
        Self {
            id: v.id,
            workspace_id: v.workspace_id,
            raw_parent_id: v.raw_parent_id,
            effective_parent_id: v.effective_parent_id,
            has_cycle_conflict: v.has_cycle_conflict,
            name: v.name,
            description: v.description,
            status: v.status,
            priority: v.priority,
            sort_key: v.sort_key,
            tags: v.tags,
            foreign_sync_ids,
            deleted: v.deleted,
        }
    }
}

impl From<ProjectView> for nyd_core::ProjectView {
    fn from(v: ProjectView) -> Self {
        let foreign_sync_ids = v
            .foreign_sync_ids
            .into_iter()
            .map(|(k, s)| {
                let val = serde_json::from_str(&s).unwrap_or(serde_json::Value::String(s));
                (k, val)
            })
            .collect();
        Self {
            id: v.id,
            workspace_id: v.workspace_id,
            raw_parent_id: v.raw_parent_id,
            effective_parent_id: v.effective_parent_id,
            has_cycle_conflict: v.has_cycle_conflict,
            name: v.name,
            description: v.description,
            status: v.status,
            priority: v.priority,
            sort_key: v.sort_key,
            tags: v.tags,
            foreign_sync_ids,
            deleted: v.deleted,
        }
    }
}

impl PartialEq<nyd_core::ProjectView> for ProjectView {
    fn eq(&self, other: &nyd_core::ProjectView) -> bool {
        self == &ProjectView::from(other.clone())
    }
}

impl PartialEq<ProjectView> for nyd_core::ProjectView {
    fn eq(&self, other: &ProjectView) -> bool {
        other == self
    }
}

impl From<nyd_core::TaskDueView> for TaskDueView {
    fn from(v: nyd_core::TaskDueView) -> Self {
        Self {
            date: v.date,
            datetime: v.datetime,
            timezone: v.timezone,
        }
    }
}

impl From<TaskDueView> for nyd_core::TaskDueView {
    fn from(v: TaskDueView) -> Self {
        Self {
            date: v.date,
            datetime: v.datetime,
            timezone: v.timezone,
        }
    }
}

impl PartialEq<nyd_core::TaskDueView> for TaskDueView {
    fn eq(&self, other: &nyd_core::TaskDueView) -> bool {
        self == &TaskDueView::from(other.clone())
    }
}

impl PartialEq<TaskDueView> for nyd_core::TaskDueView {
    fn eq(&self, other: &TaskDueView) -> bool {
        other == self
    }
}

impl From<nyd_core::TaskDeadlineView> for TaskDeadlineView {
    fn from(v: nyd_core::TaskDeadlineView) -> Self {
        Self {
            date: v.date,
            lang: v.lang,
        }
    }
}

impl From<TaskDeadlineView> for nyd_core::TaskDeadlineView {
    fn from(v: TaskDeadlineView) -> Self {
        Self {
            date: v.date,
            lang: v.lang,
        }
    }
}

impl PartialEq<nyd_core::TaskDeadlineView> for TaskDeadlineView {
    fn eq(&self, other: &nyd_core::TaskDeadlineView) -> bool {
        self == &TaskDeadlineView::from(other.clone())
    }
}

impl PartialEq<TaskDeadlineView> for nyd_core::TaskDeadlineView {
    fn eq(&self, other: &TaskDeadlineView) -> bool {
        other == self
    }
}

impl From<nyd_core::TaskDurationView> for TaskDurationView {
    fn from(v: nyd_core::TaskDurationView) -> Self {
        Self {
            amount: v.amount,
            unit: v.unit,
        }
    }
}

impl From<TaskDurationView> for nyd_core::TaskDurationView {
    fn from(v: TaskDurationView) -> Self {
        Self {
            amount: v.amount,
            unit: v.unit,
        }
    }
}

impl PartialEq<nyd_core::TaskDurationView> for TaskDurationView {
    fn eq(&self, other: &nyd_core::TaskDurationView) -> bool {
        self == &TaskDurationView::from(other.clone())
    }
}

impl PartialEq<TaskDurationView> for nyd_core::TaskDurationView {
    fn eq(&self, other: &TaskDurationView) -> bool {
        other == self
    }
}

impl From<nyd_core::TaskView> for TaskView {
    fn from(v: nyd_core::TaskView) -> Self {
        Self {
            id: v.id,
            workspace_id: v.workspace_id,
            project_id: v.project_id,
            section_id: v.section_id,
            parent_task_id: v.parent_task_id,
            title: v.title,
            description: v.description,
            status: v.status,
            is_completed: v.is_completed,
            priority: v.priority,
            sort_key: v.sort_key,
            day_order: v.day_order,
            is_collapsed: v.is_collapsed,
            creator_id: v.creator_id,
            assignee_id: v.assignee_id,
            assigner_id: v.assigner_id,
            completed_by_id: v.completed_by_id,
            start_date: v.start_date,
            due_date: v.due_date,
            due: v.due.map(Into::into),
            recurrence: v.recurrence.map(|r| r.to_json()),
            deadline: v.deadline.map(Into::into),
            duration: v.duration.map(Into::into),
            completed_at: v.completed_at,
            tags: v.tags,
            labels: v.labels,
            assignees: v.assignees,
            foreign_sync_ids: v
                .foreign_sync_ids
                .into_iter()
                .map(|(k, val)| {
                    let s = match val {
                        serde_json::Value::String(s) => s,
                        other => serde_json::to_string(&other).unwrap_or_default(),
                    };
                    (k, s)
                })
                .collect(),
            url: v.url,
            created_at: v.created_at,
            updated_at: v.updated_at,
            deleted: v.deleted,
        }
    }
}

impl From<TaskView> for nyd_core::TaskView {
    fn from(v: TaskView) -> Self {
        Self {
            id: v.id,
            workspace_id: v.workspace_id,
            project_id: v.project_id,
            section_id: v.section_id,
            parent_task_id: v.parent_task_id,
            title: v.title,
            description: v.description,
            status: v.status,
            is_completed: v.is_completed,
            priority: v.priority,
            sort_key: v.sort_key,
            day_order: v.day_order,
            is_collapsed: v.is_collapsed,
            creator_id: v.creator_id,
            assignee_id: v.assignee_id,
            assigner_id: v.assigner_id,
            completed_by_id: v.completed_by_id,
            start_date: v.start_date,
            due_date: v.due_date,
            due: v.due.map(Into::into),
            recurrence: v
                .recurrence
                .and_then(|s| nyd_core::RecurrenceRule::from_json(&s).ok()),
            deadline: v.deadline.map(Into::into),
            duration: v.duration.map(Into::into),
            completed_at: v.completed_at,
            tags: v.tags,
            labels: v.labels,
            assignees: v.assignees,
            foreign_sync_ids: v
                .foreign_sync_ids
                .into_iter()
                .map(|(k, s)| {
                    let val = serde_json::from_str(&s).unwrap_or(serde_json::Value::String(s));
                    (k, val)
                })
                .collect(),
            url: v.url,
            created_at: v.created_at,
            updated_at: v.updated_at,
            deleted: v.deleted,
        }
    }
}

impl PartialEq<nyd_core::TaskView> for TaskView {
    fn eq(&self, other: &nyd_core::TaskView) -> bool {
        self == &TaskView::from(other.clone())
    }
}

impl PartialEq<TaskView> for nyd_core::TaskView {
    fn eq(&self, other: &TaskView) -> bool {
        other == self
    }
}

#[derive(Debug, Clone, Default, uniffi::Record)]
pub struct CreateProjectInput {
    pub workspace_id: String,
    pub name: String,
    pub description: String,
    pub parent_project_id: Option<String>,
    pub foreign_sync_ids: HashMap<String, String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl From<nyd_core::CreateProjectInput> for CreateProjectInput {
    fn from(v: nyd_core::CreateProjectInput) -> Self {
        Self {
            workspace_id: v.workspace_id,
            name: v.name,
            description: v.description,
            parent_project_id: v.parent_project_id,
            foreign_sync_ids: v
                .foreign_sync_ids
                .into_iter()
                .map(|(k, val)| {
                    let s = match val {
                        serde_json::Value::String(s) => s,
                        other => serde_json::to_string(&other).unwrap_or_default(),
                    };
                    (k, s)
                })
                .collect(),
            created_at: v.created_at,
            updated_at: v.updated_at,
        }
    }
}

#[derive(Debug, Clone, Default, uniffi::Record)]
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
    pub foreign_sync_ids: HashMap<String, String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl From<nyd_core::UpdateProjectInput> for UpdateProjectInput {
    fn from(v: nyd_core::UpdateProjectInput) -> Self {
        let mut fids = HashMap::new();
        if let Some(map) = v.foreign_sync_ids {
            for (k, val) in map {
                let s = match val {
                    serde_json::Value::String(s) => s,
                    other => serde_json::to_string(&other).unwrap_or_default(),
                };
                fids.insert(k, s);
            }
        }
        if let Some((k, val)) = v.set_foreign_sync_id {
            let s = match val {
                serde_json::Value::String(s) => s,
                other => serde_json::to_string(&other).unwrap_or_default(),
            };
            fids.insert(k, s);
        }
        Self {
            workspace_id: v.workspace_id,
            project_id: v.project_id,
            name: v.name,
            description: v.description,
            parent_project_id: v.parent_project_id,
            clear_parent_project: v.clear_parent_project,
            status: v.status,
            priority: v.priority,
            sort_key: v.sort_key,
            foreign_sync_ids: fids,
            created_at: v.created_at,
            updated_at: v.updated_at,
        }
    }
}

#[derive(Debug, Clone, Default, uniffi::Record)]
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
    pub recurrence: Option<String>,
    pub deadline: Option<TaskDeadlineView>,
    pub duration: Option<TaskDurationView>,
    pub labels: Vec<String>,
    pub assignee_id: Option<String>,
    pub foreign_sync_ids: HashMap<String, String>,
    pub url: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl From<nyd_core::CreateTaskInput> for CreateTaskInput {
    fn from(v: nyd_core::CreateTaskInput) -> Self {
        Self {
            workspace_id: v.workspace_id,
            project_id: v.project_id,
            section_id: v.section_id,
            parent_task_id: v.parent_task_id,
            title: v.title,
            description: v.description,
            priority: v.priority,
            due_date: v.due_date,
            due: v.due.map(Into::into),
            recurrence: v.recurrence.map(|r| r.to_json()),
            deadline: v.deadline.map(Into::into),
            duration: v.duration.map(Into::into),
            labels: v.labels,
            assignee_id: v.assignee_id,
            foreign_sync_ids: v
                .foreign_sync_ids
                .into_iter()
                .map(|(k, val)| {
                    let s = match val {
                        serde_json::Value::String(s) => s,
                        other => serde_json::to_string(&other).unwrap_or_default(),
                    };
                    (k, s)
                })
                .collect(),
            url: v.url,
            created_at: v.created_at,
            updated_at: v.updated_at,
        }
    }
}

#[derive(Debug, Clone, Default, uniffi::Record)]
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
    pub recurrence: Option<String>,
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
    pub foreign_sync_ids: HashMap<String, String>,
}

impl From<nyd_core::UpdateTaskInput> for UpdateTaskInput {
    fn from(v: nyd_core::UpdateTaskInput) -> Self {
        Self {
            workspace_id: v.workspace_id,
            task_id: v.task_id,
            title: v.title,
            description: v.description,
            project_id: v.project_id,
            clear_project: v.clear_project,
            section_id: v.section_id,
            clear_section: v.clear_section,
            status: v.status,
            is_completed: v.is_completed,
            priority: v.priority,
            day_order: v.day_order,
            is_collapsed: v.is_collapsed,
            assignee_id: v.assignee_id,
            assigner_id: v.assigner_id,
            sort_key: v.sort_key,
            due_date: v.due_date,
            due: v.due.map(Into::into),
            recurrence: v.recurrence.map(|r| r.to_json()),
            clear_recurrence: v.clear_recurrence,
            deadline: v.deadline.map(Into::into),
            duration: v.duration.map(Into::into),
            url: v.url,
            created_at: v.created_at,
            updated_at: v.updated_at,
            add_tags: v.add_tags,
            remove_tags: v.remove_tags,
            add_labels: v.add_labels,
            remove_labels: v.remove_labels,
            add_assignees: v.add_assignees,
            remove_assignees: v.remove_assignees,
            foreign_sync_ids: v
                .foreign_sync_ids
                .unwrap_or_default()
                .into_iter()
                .map(|(k, val)| {
                    let s = match val {
                        serde_json::Value::String(s) => s,
                        other => serde_json::to_string(&other).unwrap_or_default(),
                    };
                    (k, s)
                })
                .collect(),
        }
    }
}

impl From<UpdateTaskInput> for nyd_core::UpdateTaskInput {
    fn from(v: UpdateTaskInput) -> Self {
        let fids: std::collections::BTreeMap<String, serde_json::Value> = v
            .foreign_sync_ids
            .into_iter()
            .map(|(k, s)| {
                let val = serde_json::from_str(&s).unwrap_or(serde_json::Value::String(s));
                (k, val)
            })
            .collect();
        Self {
            workspace_id: v.workspace_id,
            task_id: v.task_id,
            title: v.title,
            description: v.description,
            project_id: v.project_id,
            clear_project: v.clear_project,
            section_id: v.section_id,
            clear_section: v.clear_section,
            status: v.status,
            is_completed: v.is_completed,
            priority: v.priority,
            day_order: v.day_order,
            is_collapsed: v.is_collapsed,
            assignee_id: v.assignee_id,
            assigner_id: v.assigner_id,
            sort_key: v.sort_key,
            due_date: v.due_date,
            due: v.due.map(Into::into),
            recurrence: v
                .recurrence
                .and_then(|s| nyd_core::RecurrenceRule::from_json(&s).ok()),
            clear_recurrence: v.clear_recurrence,
            deadline: v.deadline.map(Into::into),
            duration: v.duration.map(Into::into),
            url: v.url,
            created_at: v.created_at,
            updated_at: v.updated_at,
            add_tags: v.add_tags,
            remove_tags: v.remove_tags,
            add_labels: v.add_labels,
            remove_labels: v.remove_labels,
            add_assignees: v.add_assignees,
            remove_assignees: v.remove_assignees,
            foreign_sync_ids: if fids.is_empty() { None } else { Some(fids) },
            set_foreign_sync_id: None,
            remove_foreign_sync_id: None,
        }
    }
}

#[derive(Debug, Clone, Default, uniffi::Record)]
pub struct TaskFilter {
    pub workspace_id: String,
    pub include_deleted: bool,
    pub filter: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, uniffi::Record)]
pub struct SavedFilterView {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub query: String,
    pub color: Option<String>,
    pub sort_key: String,
    pub task_count: u32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, uniffi::Record)]
pub struct SyncResult {
    pub workspace_id: String,
    pub last_seen_workspace_seq: u64,
    pub active_documents_count: u32,
    pub frames_sent: u32,
    pub frames_received: u32,
}
