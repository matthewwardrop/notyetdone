use colored::Colorize;
use nyd_sdk::{CreateProjectInput, NydClient, UpdateProjectInput};

use crate::cli::ProjectAction;
use crate::commands::task::try_sync;
use crate::config::CliConfig;
use crate::output;

pub async fn handle_project(
    action: ProjectAction,
    client: &NydClient,
    config: &CliConfig,
    server_flag: Option<&str>,
    token_flag: Option<&str>,
    workspace_id: &str,
    is_json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let ws_id = workspace_id.to_string();

    match action {
        ProjectAction::List { all } => {
            let projects = client.list_projects(ws_id, all)?;
            output::print_projects(&projects, is_json);
        }

        ProjectAction::Get { id } => {
            let full_id = client.resolve_project_id(ws_id.clone(), id)?;
            let proj = client.get_project(ws_id, full_id)?;
            output::print_project(&proj, is_json);
        }

        ProjectAction::Create {
            name,
            desc,
            parent,
            sync: should_sync,
        } => {
            let parent_id = if let Some(p) = parent {
                Some(client.resolve_project_id(ws_id.clone(), p)?)
            } else {
                None
            };

            let input = CreateProjectInput {
                workspace_id: ws_id.clone(),
                name,
                description: desc.unwrap_or_default(),
                parent_project_id: parent_id,
                foreign_sync_ids: Default::default(),
                created_at: None,
                updated_at: None,
            };

            let created = client.create_project(input)?;

            if !is_json {
                println!(
                    "{} Created project {}: \"{}\"",
                    "✓".green().bold(),
                    &created.id[..8].cyan(),
                    created.name.bold()
                );
            }

            if should_sync {
                try_sync(client, config, server_flag, token_flag, &ws_id, is_json).await?;
            }

            if is_json {
                output::print_json(&created);
            }
        }

        ProjectAction::Update {
            id,
            name,
            desc,
            parent,
            sync: should_sync,
        } => {
            let full_id = client.resolve_project_id(ws_id.clone(), id)?;
            let parent_id = if let Some(p) = parent {
                Some(client.resolve_project_id(ws_id.clone(), p)?)
            } else {
                None
            };

            let input = UpdateProjectInput {
                workspace_id: ws_id.clone(),
                project_id: full_id.clone(),
                name,
                description: desc,
                parent_project_id: parent_id,
                clear_parent_project: false,
                status: None,
                priority: None,
                sort_key: None,
                foreign_sync_ids: Default::default(),
                created_at: None,
                updated_at: None,
            };

            let updated = client.update_project(input)?;

            if !is_json {
                println!(
                    "{} Updated project {}: \"{}\"",
                    "✓".green().bold(),
                    &updated.id[..8].cyan(),
                    updated.name.bold()
                );
            }

            if should_sync {
                try_sync(client, config, server_flag, token_flag, &ws_id, is_json).await?;
            }

            if is_json {
                output::print_json(&updated);
            }
        }

        ProjectAction::Delete { id, sync: should_sync } => {
            let full_id = client.resolve_project_id(ws_id.clone(), id)?;
            client.delete_project(ws_id.clone(), full_id.clone(), None)?;

            if !is_json {
                println!("{} Deleted project {}", "✓".green().bold(), &full_id[..8].cyan());
            }

            if should_sync {
                try_sync(client, config, server_flag, token_flag, &ws_id, is_json).await?;
            }

            if is_json {
                output::print_json(&serde_json::json!({
                    "status": "deleted",
                    "project_id": full_id,
                }));
            }
        }
    }

    Ok(())
}
