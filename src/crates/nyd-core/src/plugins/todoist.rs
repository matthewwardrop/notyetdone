use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use serde::{Deserialize, Serialize};

use crate::dto::{
    CreateProjectInput, CreateTaskInput, TaskDeadlineView, TaskDueView, TaskDurationView,
    UpdateProjectInput, UpdateTaskInput,
};
use crate::extract_primary_foreign_id;
use super::{ExportContext, ExportResult, Exporter, ImportContext, ImportResult, Importer};

fn string_or_number<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StrOrNum {
        String(String),
        I64(i64),
        U64(u64),
        F64(f64),
    }

    let sn = StrOrNum::deserialize(deserializer)?;
    Ok(match sn {
        StrOrNum::String(s) => s,
        StrOrNum::I64(n) => n.to_string(),
        StrOrNum::U64(n) => n.to_string(),
        StrOrNum::F64(n) => n.to_string(),
    })
}

fn opt_string_or_number<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StrOrNum {
        String(String),
        I64(i64),
        U64(u64),
        F64(f64),
    }

    let opt: Option<StrOrNum> = Option::deserialize(deserializer)?;
    Ok(opt.map(|sn| match sn {
        StrOrNum::String(s) => s,
        StrOrNum::I64(n) => n.to_string(),
        StrOrNum::U64(n) => n.to_string(),
        StrOrNum::F64(n) => n.to_string(),
    }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistProject {
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_favorite: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_inbox_project: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistTask {
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub section_id: Option<String>,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, alias = "checked")]
    pub is_completed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<TodoistDue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<TodoistDeadline>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<TodoistDuration>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistDue {
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datetime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default)]
    pub is_recurring: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistDeadline {
    #[serde(default)]
    pub date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistDuration {
    #[serde(default)]
    pub amount: u32,
    #[serde(default)]
    pub unit: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TodoistExport {
    #[serde(default)]
    pub projects: Vec<TodoistProject>,
    #[serde(default, alias = "items")]
    pub tasks: Vec<TodoistTask>,
}

pub struct TodoistImporter;
pub struct TodoistExporter;

fn parse_todoist_projects(val_arr: &[serde_json::Value], errors: &mut Vec<String>) -> Vec<TodoistProject> {
    let mut projects = Vec::new();
    for v in val_arr {
        match serde_json::from_value::<TodoistProject>(v.clone()) {
            Ok(p) => projects.push(p),
            Err(e) => errors.push(format!("Failed to parse Todoist project: {e}")),
        }
    }
    projects
}

fn parse_todoist_tasks(val_arr: &[serde_json::Value], errors: &mut Vec<String>) -> Vec<TodoistTask> {
    let mut tasks = Vec::new();
    for v in val_arr {
        match serde_json::from_value::<TodoistTask>(v.clone()) {
            Ok(t) => tasks.push(t),
            Err(e) => errors.push(format!("Failed to parse Todoist task: {e}")),
        }
    }
    tasks
}

impl Importer for TodoistImporter {
    fn name(&self) -> &'static str {
        "todoist"
    }

    fn description(&self) -> &'static str {
        "Todoist JSON export and REST/Sync format"
    }

    fn import(
        &self,
        reader: &mut dyn Read,
        ctx: &ImportContext,
    ) -> Result<ImportResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut raw = String::new();
        reader.read_to_string(&mut raw)?;

        let mut tasks_created = 0;
        let mut tasks_updated = 0;
        let mut projects_created = 0;
        let mut projects_updated = 0;
        let mut errors = Vec::new();
        let ws_id = ctx.workspace_id.to_string();

        let mut project_mapping: HashMap<String, String> = HashMap::new();
        let mut task_mapping: HashMap<String, String> = HashMap::new();

        let root: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|e| format!("Input is not valid JSON: {e}"))?;

        let mut projects = Vec::new();
        let mut tasks = Vec::new();

        if let Some(p_val) = root.get("projects") {
            if let Some(arr) = p_val.as_array() {
                projects.extend(parse_todoist_projects(arr, &mut errors));
            } else if let Some(arr) = p_val.get("results").and_then(|r| r.as_array()) {
                projects.extend(parse_todoist_projects(arr, &mut errors));
            }
        }

        let t_val = root.get("tasks").or_else(|| root.get("items"));
        if let Some(t_val) = t_val {
            if let Some(arr) = t_val.as_array() {
                tasks.extend(parse_todoist_tasks(arr, &mut errors));
            } else if let Some(arr) = t_val.get("results").and_then(|r| r.as_array()) {
                tasks.extend(parse_todoist_tasks(arr, &mut errors));
            }
        }

        // If top-level is an array or has a single "results" array
        let top_array = root.as_array().or_else(|| root.get("results").and_then(|r| r.as_array()));
        if let Some(arr) = top_array {
            for v in arr {
                if v.get("content").is_some() {
                    match serde_json::from_value::<TodoistTask>(v.clone()) {
                        Ok(t) => tasks.push(t),
                        Err(e) => errors.push(format!("Failed to parse Todoist task: {e}")),
                    }
                } else if v.get("name").is_some() {
                    match serde_json::from_value::<TodoistProject>(v.clone()) {
                        Ok(p) => projects.push(p),
                        Err(e) => errors.push(format!("Failed to parse Todoist project: {e}")),
                    }
                }
            }
        }

        let has_todoist_structure = (root.is_object()
            && (root.get("projects").is_some()
                || root.get("tasks").is_some()
                || root.get("items").is_some()
                || root.get("results").is_some()))
            || root.is_array();

        if projects.is_empty() && tasks.is_empty() && !has_todoist_structure {
            return Err("Input is not valid Todoist JSON data".into());
        }

        let mut inbox_project_ids: std::collections::HashSet<String> = std::collections::HashSet::new();

        // 1. Import Projects
        for proj in projects {
            let is_inbox = proj.is_inbox_project == Some(true)
                || (proj.is_inbox_project.is_none()
                    && proj.parent_id.is_none()
                    && proj.name.eq_ignore_ascii_case("Inbox"));
            if is_inbox {
                inbox_project_ids.insert(proj.id);
                continue;
            }

            let existing_id = ctx.store.find_by_foreign_id(&ws_id, "project", "todoist", &proj.id)?;

            let parent_id = proj.parent_id
                .as_ref()
                .and_then(|p| {
                    project_mapping.get(p).cloned().or_else(|| {
                        ctx.store.find_by_foreign_id(&ws_id, "project", "todoist", p).ok().flatten()
                    })
                });

            if let Some(taskdb_id) = existing_id {
                let update = UpdateProjectInput {
                    workspace_id: ws_id.clone(),
                    project_id: taskdb_id.clone(),
                    name: Some(proj.name),
                    description: None,
                    parent_project_id: parent_id,
                    clear_parent_project: false,
                    status: None,
                    priority: None,
                    sort_key: None,
                    foreign_sync_ids: None,
                    set_foreign_sync_id: Some(("todoist".into(), serde_json::json!(proj.id))),
                    remove_foreign_sync_id: None,
                    created_at: None,
                    updated_at: None,
                };
                if ctx.store.update_project(update).is_ok() {
                    projects_updated += 1;
                    project_mapping.insert(proj.id, taskdb_id);
                }
            } else {
                let mut foreign_sync_ids = BTreeMap::new();
                foreign_sync_ids.insert("todoist".into(), serde_json::json!(proj.id));
                let input = CreateProjectInput {
                    workspace_id: ws_id.clone(),
                    name: proj.name,
                    description: String::new(),
                    parent_project_id: parent_id,
                    foreign_sync_ids,
                    created_at: None,
                    updated_at: None,
                };
                match ctx.store.create_project(input) {
                    Ok(created) => {
                        projects_created += 1;
                        project_mapping.insert(proj.id, created.id);
                    }
                    Err(e) => errors.push(format!("Failed to create project {}: {e}", proj.id)),
                }
            }
        }

        // 2. Import Tasks
        for task in tasks {
            let is_inbox_task = task
                .project_id
                .as_deref()
                .map(|p| inbox_project_ids.contains(p))
                .unwrap_or(false);

            let mapped_project = if is_inbox_task {
                None
            } else {
                task.project_id
                    .as_ref()
                    .and_then(|p| {
                        project_mapping.get(p).cloned().or_else(|| {
                            ctx.store.find_by_foreign_id(&ws_id, "project", "todoist", p).ok().flatten()
                        })
                    })
                    .or_else(|| ctx.default_project_id.clone())
            };

            let parent_task_id = task.parent_id
                .as_ref()
                .and_then(|p| {
                    task_mapping.get(p).cloned().or_else(|| {
                        ctx.store.find_by_foreign_id(&ws_id, "task", "todoist", p).ok().flatten()
                    })
                });

            // Convert Todoist priority (4=Urgent..1=Normal) to NotYetDone priority (1=Urgent..4=Low)
            let nyd_priority = task.priority.map(|p| (5 - p).clamp(1, 4));

            let due_view = task.due.as_ref().and_then(|d| {
                let d_str = d.date.clone()
                    .or_else(|| d.datetime.as_ref().map(|dt| if dt.len() >= 10 { dt[..10].to_string() } else { dt.clone() }));
                d_str.map(|dt| TaskDueView {
                    date: dt,
                    datetime: d.datetime.clone(),
                    timezone: d.timezone.clone(),
                    string: d.string.clone(),
                    lang: None,
                    is_recurring: d.is_recurring,
                })
            });

            let deadline_view = task.deadline.as_ref().and_then(|dl| {
                dl.date.as_ref().map(|dt| TaskDeadlineView {
                    date: dt.clone(),
                    lang: None,
                })
            });

            let duration_view = task.duration.map(|dur| TaskDurationView {
                amount: dur.amount,
                unit: dur.unit,
            });

            let existing_id = ctx.store.find_by_foreign_id(&ws_id, "task", "todoist", &task.id)?;

            if let Some(taskdb_id) = existing_id {
                let update = UpdateTaskInput {
                    workspace_id: ws_id.clone(),
                    task_id: taskdb_id.clone(),
                    title: Some(task.content),
                    description: Some(task.description),
                    project_id: mapped_project,
                    clear_project: is_inbox_task,
                    section_id: None,
                    clear_section: false,
                    status: if task.is_completed { Some("done".into()) } else { Some("todo".into()) },
                    is_completed: Some(task.is_completed),
                    priority: nyd_priority,
                    day_order: None,
                    is_collapsed: None,
                    assignee_id: None,
                    assigner_id: None,
                    sort_key: None,
                    due_date: due_view.as_ref().map(|d| d.date.clone()),
                    due: due_view,
                    deadline: deadline_view,
                    duration: duration_view,
                    foreign_sync_ids: None,
                    set_foreign_sync_id: Some(("todoist".into(), serde_json::json!(task.id))),
                    remove_foreign_sync_id: None,
                    url: task.url,
                    created_at: task.created_at,
                    updated_at: None,
                    add_tags: Vec::new(),
                    remove_tags: Vec::new(),
                    add_labels: task.labels,
                    remove_labels: Vec::new(),
                    add_assignees: Vec::new(),
                    remove_assignees: Vec::new(),
                };

                match ctx.store.update_task(update) {
                    Ok(updated) => {
                        tasks_updated += 1;
                        task_mapping.insert(task.id, updated.id);
                    }
                    Err(e) => errors.push(format!("Failed to update task {}: {e}", task.id)),
                }
            } else {
                let mut foreign_sync_ids = BTreeMap::new();
                foreign_sync_ids.insert("todoist".into(), serde_json::json!(task.id));
                let input = CreateTaskInput {
                    workspace_id: ws_id.clone(),
                    project_id: mapped_project,
                    section_id: None,
                    parent_task_id,
                    title: task.content,
                    description: task.description,
                    priority: nyd_priority,
                    due_date: due_view.as_ref().map(|d| d.date.clone()),
                    due: due_view,
                    deadline: deadline_view,
                    duration: duration_view,
                    labels: task.labels,
                    assignee_id: None,
                    foreign_sync_ids,
                    url: task.url,
                    created_at: task.created_at,
                    updated_at: None,
                };

                match ctx.store.create_task(input) {
                    Ok(created) => {
                        tasks_created += 1;
                        task_mapping.insert(task.id, created.id.clone());
                        if task.is_completed {
                            let _ = ctx.store.update_task(UpdateTaskInput {
                                workspace_id: ws_id.clone(),
                                task_id: created.id,
                                status: Some("done".into()),
                                is_completed: Some(true),
                                ..Default::default()
                            });
                        }
                    }
                    Err(e) => errors.push(format!("Failed to create task {}: {e}", task.id)),
                }
            }
        }

        Ok(ImportResult {
            format: "todoist".to_string(),
            tasks_created,
            tasks_updated,
            projects_created,
            projects_updated,
            errors,
        })
    }
}

impl Exporter for TodoistExporter {
    fn name(&self) -> &'static str {
        "todoist"
    }

    fn description(&self) -> &'static str {
        "Todoist JSON export format"
    }

    fn export(
        &self,
        writer: &mut dyn Write,
        ctx: &ExportContext,
    ) -> Result<ExportResult, Box<dyn std::error::Error + Send + Sync>> {
        let ws_id = ctx.workspace_id.to_string();

        let mut projects = ctx.store.list_projects(&ws_id)?;
        if let Some(ref pid) = ctx.project_id {
            projects.retain(|p| &p.id == pid);
        }

        let mut tasks = ctx.store.query_tasks(&ws_id, ctx.project_id.as_deref(), ctx.include_completed)?;
        if !ctx.include_completed {
            tasks.retain(|t| !t.is_completed && !t.deleted);
        }

        let td_projects: Vec<TodoistProject> = projects
            .iter()
            .map(|p| {
                let ext_id = p
                    .foreign_sync_ids
                    .get("todoist")
                    .and_then(extract_primary_foreign_id)
                    .unwrap_or_else(|| p.id.clone());
                let parent_id = p.effective_parent_id.as_ref().map(|eff| {
                    projects
                        .iter()
                        .find(|pr| &pr.id == eff)
                        .and_then(|pr| pr.foreign_sync_ids.get("todoist").and_then(extract_primary_foreign_id))
                        .unwrap_or_else(|| eff.clone())
                });
                TodoistProject {
                    id: ext_id,
                    name: p.name.clone(),
                    parent_id,
                    order: None,
                    color: None,
                    is_favorite: Some(false),
                    is_inbox_project: Some(false),
                }
            })
            .collect();

        let td_tasks: Vec<TodoistTask> = tasks
            .iter()
            .map(|t| {
                let ext_id = t
                    .foreign_sync_ids
                    .get("todoist")
                    .and_then(extract_primary_foreign_id)
                    .unwrap_or_else(|| t.id.clone());

                let mapped_proj = t.project_id.as_ref().map(|pid| {
                    projects
                        .iter()
                        .find(|pr| &pr.id == pid)
                        .and_then(|pr| pr.foreign_sync_ids.get("todoist").and_then(extract_primary_foreign_id))
                        .unwrap_or_else(|| pid.clone())
                });

                let mapped_parent = t.parent_task_id.as_ref().map(|parent_id| {
                    tasks
                        .iter()
                        .find(|tk| &tk.id == parent_id)
                        .and_then(|tk| tk.foreign_sync_ids.get("todoist").and_then(extract_primary_foreign_id))
                        .unwrap_or_else(|| parent_id.clone())
                });

                let td_priority = t.priority.map(|p| (5 - p).clamp(1, 4)).unwrap_or(1);

                let due = t.due.as_ref().map(|d| TodoistDue {
                    date: Some(d.date.clone()),
                    datetime: d.datetime.clone(),
                    string: d.string.clone(),
                    timezone: d.timezone.clone(),
                    is_recurring: d.is_recurring,
                });

                let deadline = t.deadline.as_ref().map(|dl| TodoistDeadline {
                    date: Some(dl.date.clone()),
                });

                let duration = t.duration.as_ref().map(|dur| TodoistDuration {
                    amount: dur.amount,
                    unit: dur.unit.clone(),
                });

                TodoistTask {
                    id: ext_id,
                    project_id: mapped_proj,
                    section_id: None,
                    content: t.title.clone(),
                    description: t.description.clone(),
                    is_completed: t.is_completed,
                    priority: Some(td_priority),
                    due,
                    deadline,
                    duration,
                    labels: t.labels.clone(),
                    parent_id: mapped_parent,
                    url: t.url.clone(),
                    created_at: Some(t.created_at.clone()),
                }
            })
            .collect();

        let export_data = TodoistExport {
            projects: td_projects,
            tasks: td_tasks,
        };

        let json_str = serde_json::to_string_pretty(&export_data)?;
        writer.write_all(json_str.as_bytes())?;
        writer.write_all(b"\n")?;

        Ok(ExportResult {
            format: "todoist".to_string(),
            tasks_exported: export_data.tasks.len(),
            projects_exported: export_data.projects.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize_numeric_and_string_ids() {
        let task_json = r#"{
            "id": 123456789,
            "content": "Test Task",
            "project_id": 987654321,
            "parent_id": null,
            "priority": 4
        }"#;
        let task: TodoistTask = serde_json::from_str(task_json).expect("deserialize numeric task id");
        assert_eq!(task.id, "123456789");
        assert_eq!(task.project_id.as_deref(), Some("987654321"));
        assert_eq!(task.priority, Some(4));

        let proj_json = r#"{
            "id": 555666,
            "name": "Projects with Numeric ID"
        }"#;
        let proj: TodoistProject = serde_json::from_str(proj_json).expect("deserialize numeric proj id");
        assert_eq!(proj.id, "555666");
        assert_eq!(proj.name, "Projects with Numeric ID");
    }

    #[test]
    fn test_deserialize_due_with_string_or_datetime() {
        let task_json = r#"{
            "id": "t1",
            "content": "Due test",
            "due": {
                "date": "2026-11-16",
                "datetime": "2026-11-16T12:00:00Z",
                "string": "today at 12pm",
                "is_recurring": false
            }
        }"#;
        let task: TodoistTask = serde_json::from_str(task_json).expect("deserialize task with due");
        assert_eq!(task.due.as_ref().and_then(|d| d.date.as_deref()), Some("2026-11-16"));
    }
}
