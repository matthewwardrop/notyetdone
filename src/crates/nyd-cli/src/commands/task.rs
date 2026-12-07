use chrono::Utc;
use colored::Colorize;
use nyd_sdk::{
    CreateTaskInput, NydClient, TaskDeadlineView, TaskDueView, TaskDurationView, TaskFilter,
    UpdateTaskInput,
};
use uuid::Uuid;

use crate::cli::TaskAction;
use crate::config::CliConfig;
use crate::output;
use crate::sync;

fn parse_due_date(input: &str) -> String {
    let lower = input.trim().to_lowercase();
    match lower.as_str() {
        "today" => Utc::now().format("%Y-%m-%d").to_string(),
        "tomorrow" => (Utc::now() + chrono::Duration::days(1))
            .format("%Y-%m-%d")
            .to_string(),
        "yesterday" => (Utc::now() - chrono::Duration::days(1))
            .format("%Y-%m-%d")
            .to_string(),
        _ => input.trim().to_string(),
    }
}

fn parse_duration(input: &str) -> Option<TaskDurationView> {
    let clean = input.trim();
    if clean.ends_with('m') || clean.ends_with("min") {
        let num_str = clean.trim_end_matches("min").trim_end_matches('m');
        if let Ok(amount) = num_str.parse::<u32>() {
            return Some(TaskDurationView {
                amount,
                unit: "minute".to_string(),
            });
        }
    } else if clean.ends_with('h') || clean.ends_with("hr") {
        let num_str = clean.trim_end_matches("hr").trim_end_matches('h');
        if let Ok(amount) = num_str.parse::<u32>() {
            return Some(TaskDurationView {
                amount,
                unit: "hour".to_string(),
            });
        }
    }
    None
}

pub async fn handle_task(
    action: TaskAction,
    client: &NydClient,
    config: &CliConfig,
    server_flag: Option<&str>,
    token_flag: Option<&str>,
    workspace_id: &str,
    is_json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let ws_id = workspace_id.to_string();

    match action {
        TaskAction::List {
            all,
            project,
            priority,
            status,
            due,
            search,
        } => {
            if let Some(q) = search {
                let tasks = client.search_tasks(ws_id.clone(), q)?;
                let filtered: Vec<_> = tasks
                    .into_iter()
                    .filter(|t| all || !t.is_completed)
                    .collect();
                output::print_tasks(&filtered, is_json);
                return Ok(());
            }

            let proj_id = if let Some(p) = project {
                Some(client.resolve_project_id(ws_id.clone(), p)?)
            } else {
                None
            };

            let mut filter_parts = Vec::new();
            if let Some(pid) = proj_id {
                filter_parts.push(format!("projects:`{pid}`"));
            }
            if let Some(s) = status {
                filter_parts.push(format!("status:`{}`", s));
            }
            if let Some(d) = due {
                let parsed = parse_due_date(&d);
                filter_parts.push(format!("(due:`{parsed}` | due before: `{parsed}`)"));
            }

            let filter = TaskFilter {
                workspace_id: ws_id.clone(),
                include_deleted: all,
                filter: (!filter_parts.is_empty()).then(|| filter_parts.join(" & ")),
            };

            let mut tasks = client.query_tasks(filter)?;
            if !all {
                tasks.retain(|t| !t.is_completed && !t.deleted);
            }
            if let Some(pri) = priority {
                tasks.retain(|t| t.priority == Some(pri));
            }

            output::print_tasks(&tasks, is_json);
        }

        TaskAction::Get { id } => {
            let full_id = client.resolve_task_id(ws_id.clone(), id)?;
            let task = client.get_task(ws_id, full_id)?;
            output::print_task(&task, is_json);
        }

        TaskAction::Create {
            title,
            desc,
            project,
            priority,
            due,
            deadline,
            duration,
            labels,
            sync: should_sync,
        } => {
            let proj_id = if let Some(p) = project {
                Some(client.resolve_project_id(ws_id.clone(), p)?)
            } else {
                None
            };

            let label_list: Vec<String> = labels
                .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
                .unwrap_or_default();

            let due_view = due.as_deref().map(|d| {
                let parsed = parse_due_date(d);
                TaskDueView {
                    date: parsed,
                    datetime: None,
                    timezone: None,
                    string: Some(d.to_string()),
                    lang: None,
                    is_recurring: false,
                }
            });

            let duration_view = duration.as_deref().and_then(parse_duration);

            let input = CreateTaskInput {
                workspace_id: ws_id.clone(),
                project_id: proj_id,
                section_id: None,
                parent_task_id: None,
                title,
                description: desc.unwrap_or_default(),
                priority,
                due_date: due_view.as_ref().map(|d| d.date.clone()),
                due: due_view,
                deadline: deadline.map(|d| TaskDeadlineView {
                    date: parse_due_date(&d),
                    lang: None,
                }),
                duration: duration_view,
                labels: label_list,
                assignee_id: None,
                foreign_sync_ids: Default::default(),
                url: None,
                created_at: None,
                updated_at: None,
            };

            let created = client.create_task(input)?;

            if !is_json {
                println!(
                    "{} Created task {}: \"{}\"",
                    "✓".green().bold(),
                    &created.id[..8].cyan(),
                    created.title.bold()
                );
            }

            if should_sync {
                try_sync(client, config, server_flag, token_flag, &ws_id, is_json).await?;
            }

            if is_json {
                output::print_json(&created);
            }
        }

        TaskAction::Update {
            id,
            title,
            desc,
            project,
            clear_project,
            priority,
            status,
            due,
            clear_due,
            deadline,
            duration,
            add_labels,
            remove_labels,
            sync: should_sync,
        } => {
            let full_id = client.resolve_task_id(ws_id.clone(), id)?;

            let proj_id = if let Some(p) = project {
                Some(client.resolve_project_id(ws_id.clone(), p)?)
            } else {
                None
            };

            let add_label_list: Vec<String> = add_labels
                .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
                .unwrap_or_default();

            let rem_label_list: Vec<String> = remove_labels
                .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
                .unwrap_or_default();

            let due_view = due.as_deref().map(|d| {
                let parsed = parse_due_date(d);
                TaskDueView {
                    date: parsed,
                    datetime: None,
                    timezone: None,
                    string: Some(d.to_string()),
                    lang: None,
                    is_recurring: false,
                }
            });

            let duration_view = duration.as_deref().and_then(parse_duration);

            let input = UpdateTaskInput {
                workspace_id: ws_id.clone(),
                task_id: full_id.clone(),
                title,
                description: desc,
                project_id: proj_id,
                clear_project,
                section_id: None,
                clear_section: false,
                status,
                is_completed: None,
                priority,
                day_order: None,
                is_collapsed: None,
                assignee_id: None,
                assigner_id: None,
                sort_key: None,
                due_date: if clear_due {
                    None
                } else {
                    due_view.as_ref().map(|d| d.date.clone())
                },
                due: if clear_due { None } else { due_view },
                deadline: deadline.map(|d| TaskDeadlineView {
                    date: parse_due_date(&d),
                    lang: None,
                }),
                duration: duration_view,
                foreign_sync_ids: Default::default(),
                url: None,
                created_at: None,
                updated_at: None,
                add_tags: Vec::new(),
                remove_tags: Vec::new(),
                add_labels: add_label_list,
                remove_labels: rem_label_list,
                add_assignees: Vec::new(),
                remove_assignees: Vec::new(),
            };

            let updated = client.update_task(input)?;

            if !is_json {
                println!(
                    "{} Updated task {}: \"{}\"",
                    "✓".green().bold(),
                    &updated.id[..8].cyan(),
                    updated.title.bold()
                );
            }

            if should_sync {
                try_sync(client, config, server_flag, token_flag, &ws_id, is_json).await?;
            }

            if is_json {
                output::print_json(&updated);
            }
        }

        TaskAction::Complete { id, sync: should_sync } => {
            let full_id = client.resolve_task_id(ws_id.clone(), id)?;
            let input = UpdateTaskInput {
                workspace_id: ws_id.clone(),
                task_id: full_id.clone(),
                status: Some("done".to_string()),
                is_completed: Some(true),
                ..Default::default()
            };
            let updated = client.update_task(input)?;

            if !is_json {
                println!(
                    "{} Completed task {}: \"{}\"",
                    "✓".green().bold(),
                    &updated.id[..8].cyan(),
                    updated.title.dimmed()
                );
            }

            if should_sync {
                try_sync(client, config, server_flag, token_flag, &ws_id, is_json).await?;
            }

            if is_json {
                output::print_json(&updated);
            }
        }

        TaskAction::Uncomplete { id, sync: should_sync } => {
            let full_id = client.resolve_task_id(ws_id.clone(), id)?;
            let input = UpdateTaskInput {
                workspace_id: ws_id.clone(),
                task_id: full_id.clone(),
                status: Some("todo".to_string()),
                is_completed: Some(false),
                ..Default::default()
            };
            let updated = client.update_task(input)?;

            if !is_json {
                println!(
                    "{} Reopened task {}: \"{}\"",
                    "✓".green().bold(),
                    &updated.id[..8].cyan(),
                    updated.title.bold()
                );
            }

            if should_sync {
                try_sync(client, config, server_flag, token_flag, &ws_id, is_json).await?;
            }

            if is_json {
                output::print_json(&updated);
            }
        }

        TaskAction::Delete { id, sync: should_sync } => {
            let full_id = client.resolve_task_id(ws_id.clone(), id)?;
            client.delete_task(ws_id.clone(), full_id.clone(), None)?;

            if !is_json {
                println!("{} Deleted task {}", "✓".green().bold(), &full_id[..8].cyan());
            }

            if should_sync {
                try_sync(client, config, server_flag, token_flag, &ws_id, is_json).await?;
            }

            if is_json {
                output::print_json(&serde_json::json!({
                    "status": "deleted",
                    "task_id": full_id,
                }));
            }
        }

        TaskAction::Restore { id, sync: should_sync } => {
            let full_id = client.resolve_task_id(ws_id.clone(), id)?;
            let restored = client.restore_task(ws_id.clone(), full_id)?;

            if !is_json {
                println!(
                    "{} Restored task {}: \"{}\"",
                    "✓".green().bold(),
                    &restored.id[..8].cyan(),
                    restored.title.bold()
                );
            }

            if should_sync {
                try_sync(client, config, server_flag, token_flag, &ws_id, is_json).await?;
            }

            if is_json {
                output::print_json(&restored);
            }
        }
    }

    Ok(())
}

pub async fn try_sync(
    client: &NydClient,
    config: &CliConfig,
    server_flag: Option<&str>,
    token_flag: Option<&str>,
    workspace_id: &str,
    is_json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let server_url = config.resolve_server_url(server_flag);
    let token = config.resolve_token(token_flag);
    let ws_uuid = Uuid::parse_str(workspace_id)?;

    match server_url {
        Some(url) => {
            match sync::run_sync(client, &url, token.as_deref(), ws_uuid).await {
                Ok(res) => {
                    if !is_json {
                        println!(
                            "  {} Synced with {} (active docs: {}, seq: {})",
                            "↳".dimmed(),
                            url.dimmed(),
                            res.active_documents_count,
                            res.last_seen_workspace_seq
                        );
                    }
                }
                Err(e) => {
                    if !is_json {
                        eprintln!("  {} Sync failed: {e}", "↳".red());
                    }
                }
            }
        }
        None => {
            if !is_json {
                println!("  {} Saved locally (no remote server configured to sync with)", "↳".yellow());
            }
        }
    }
    Ok(())
}
