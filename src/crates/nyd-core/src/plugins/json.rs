use std::collections::HashMap;
use std::io::{Read, Write};
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::dto::{CreateProjectInput, CreateTaskInput, ProjectView, TaskView};
use super::{ExportContext, ExportResult, Exporter, ImportContext, ImportResult, Importer};

#[derive(Debug, Serialize, Deserialize)]
pub struct JsonWorkspaceExport {
    pub version: u32,
    pub workspace_id: String,
    pub exported_at: String,
    pub projects: Vec<ProjectView>,
    pub tasks: Vec<TaskView>,
}

pub struct JsonImporter;
pub struct JsonExporter;

impl Importer for JsonImporter {
    fn name(&self) -> &'static str {
        "json"
    }

    fn description(&self) -> &'static str {
        "Native NotYetDone JSON format (full workspace or task list)"
    }

    fn import(
        &self,
        reader: &mut dyn Read,
        ctx: &ImportContext,
    ) -> Result<ImportResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut raw = String::new();
        reader.read_to_string(&mut raw)?;

        let mut tasks_created = 0;
        let mut projects_created = 0;
        let mut errors = Vec::new();
        let ws_id = ctx.workspace_id.to_string();

        let mut project_id_map: HashMap<String, String> = HashMap::new();

        ctx.store.begin_batch()?;

        // Check if input is a full JsonWorkspaceExport or raw array of tasks
        if let Ok(export) = serde_json::from_str::<JsonWorkspaceExport>(&raw) {
            // Import projects first
            for proj in export.projects {
                let parent = proj.effective_parent_id.and_then(|p| project_id_map.get(&p).cloned());
                let create_input = CreateProjectInput {
                    workspace_id: ws_id.clone(),
                    name: proj.name,
                    description: proj.description,
                    parent_project_id: parent,
                    foreign_sync_ids: proj.foreign_sync_ids,
                    created_at: None,
                    updated_at: None,
                };
                match ctx.store.create_project(create_input) {
                    Ok(created) => {
                        projects_created += 1;
                        project_id_map.insert(proj.id, created.id);
                    }
                    Err(e) => {
                        errors.push(format!("Failed to import project: {e}"));
                    }
                }
            }

            // Import tasks
            for task in export.tasks {
                let mapped_proj = task
                    .project_id
                    .and_then(|p| project_id_map.get(&p).cloned())
                    .or_else(|| ctx.default_project_id.clone());

                let create_input = CreateTaskInput {
                    workspace_id: ws_id.clone(),
                    project_id: mapped_proj,
                    section_id: None,
                    parent_task_id: None,
                    title: task.title,
                    description: task.description,
                    priority: task.priority,
                    due_date: task.due_date,
                    due: task.due,
                    recurrence: task.recurrence,
                    deadline: task.deadline,
                    duration: task.duration,
                    labels: task.labels,
                    assignee_id: None,
                    foreign_sync_ids: task.foreign_sync_ids,
                    url: task.url,
                    created_at: None,
                    updated_at: None,
                };

                match ctx.store.create_task(create_input) {
                    Ok(_) => tasks_created += 1,
                    Err(e) => errors.push(format!("Failed to import task: {e}")),
                }
            }
        } else if let Ok(task_list) = serde_json::from_str::<Vec<serde_json::Value>>(&raw) {
            for item in task_list {
                let title = item.get("title")
                    .and_then(|v| v.as_str())
                    .or_else(|| item.get("content").and_then(|v| v.as_str()))
                    .unwrap_or("Untitled")
                    .to_string();

                let desc = item.get("description")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let prio = item.get("priority").and_then(|v| v.as_i64()).map(|v| v as i16);

                let labels = item.get("labels")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                    .unwrap_or_default();

                let foreign_sync_ids = item.get("foreign_sync_ids")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_default();

                let create_input = CreateTaskInput {
                    workspace_id: ws_id.clone(),
                    project_id: ctx.default_project_id.clone(),
                    section_id: None,
                    parent_task_id: None,
                    title,
                    description: desc,
                    priority: prio,
                    due_date: None,
                    due: None,
                    recurrence: None,
                    deadline: None,
                    duration: None,
                    labels,
                    assignee_id: None,
                    foreign_sync_ids,
                    url: item.get("url").and_then(|v| v.as_str()).map(|s| s.to_string()),
                    created_at: None,
                    updated_at: None,
                };

                match ctx.store.create_task(create_input) {
                    Ok(_) => tasks_created += 1,
                    Err(e) => errors.push(format!("Failed to import task: {e}")),
                }
            }
        } else {
            return Err("Input is neither a valid NotYetDone export nor a task JSON array".into());
        }

        ctx.store.commit_batch()?;

        Ok(ImportResult {
            format: "json".to_string(),
            tasks_created,
            tasks_updated: 0,
            projects_created,
            projects_updated: 0,
            errors,
            project_colors: std::collections::HashMap::new(),
        })
    }
}

impl Exporter for JsonExporter {
    fn name(&self) -> &'static str {
        "json"
    }

    fn description(&self) -> &'static str {
        "Native NotYetDone JSON format"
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

        let export_data = JsonWorkspaceExport {
            version: 1,
            workspace_id: ws_id,
            exported_at: Utc::now().to_rfc3339(),
            projects: projects.clone(),
            tasks: tasks.clone(),
        };

        let json_str = serde_json::to_string_pretty(&export_data)?;
        writer.write_all(json_str.as_bytes())?;
        writer.write_all(b"\n")?;

        Ok(ExportResult {
            format: "json".to_string(),
            tasks_exported: tasks.len(),
            projects_exported: projects.len(),
        })
    }
}
