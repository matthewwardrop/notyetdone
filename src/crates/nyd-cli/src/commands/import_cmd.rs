use colored::Colorize;
use nyd_sdk::NydClient;
use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;

use crate::cli::ImportAction;
use crate::commands::task::try_sync;
use crate::config::CliConfig;
use crate::output;
use crate::plugins::{ImportContext, PluginRegistry};

pub async fn handle_import(
    action: ImportAction,
    client: &NydClient,
    config: &CliConfig,
    server_flag: Option<&str>,
    token_flag: Option<&str>,
    workspace_id: &str,
    is_json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let registry = PluginRegistry::new();

    let (format_name, file_opt, project_opt, should_sync, todoist_token) = match action {
        ImportAction::Json {
            file,
            project,
            sync,
        } => ("json", file, project, sync, None),

        ImportAction::Todoist {
            file,
            token,
            project,
            sync,
        } => ("todoist", file, project, sync, token),
    };

    let importer = registry
        .get_importer(format_name)
        .ok_or_else(|| format!("Unknown import format '{format_name}'"))?;

    let target_project_id = if let Some(p) = project_opt {
        Some(client.resolve_project_id(workspace_id.to_string(), p)?)
    } else {
        None
    };

    let ctx = ImportContext {
        store: client,
        workspace_id,
        default_project_id: target_project_id,
    };

    // If Todoist token is provided without a file, fetch live from Todoist API
    let mut reader: Box<dyn Read> = if let Some(ref tok) = todoist_token {
        if file_opt.is_none() {
            if !is_json {
                println!("{} Fetching projects and tasks from Todoist API...", "↳".cyan());
            }
            let live_json = fetch_from_todoist_api(tok).await?;
            Box::new(std::io::Cursor::new(live_json))
        } else {
            open_reader(file_opt)?
        }
    } else {
        open_reader(file_opt)?
    };

    let result = importer
        .import(&mut reader, &ctx)
        .map_err(|e| -> Box<dyn std::error::Error> { e })?;

    if !is_json {
        println!(
            "{} Imported from {}: {} tasks created, {} tasks updated, {} projects created, {} projects updated",
            "✓".green().bold(),
            result.format.bold(),
            result.tasks_created.to_string().cyan(),
            result.tasks_updated.to_string().cyan(),
            result.projects_created.to_string().cyan(),
            result.projects_updated.to_string().cyan(),
        );

        if !result.errors.is_empty() {
            eprintln!("  {} {} errors occurred during import:", "⚠".yellow(), result.errors.len());
            for err in &result.errors {
                eprintln!("    - {err}");
            }
        }
    }

    if should_sync {
        try_sync(client, config, server_flag, token_flag, workspace_id, is_json).await?;
    }

    if is_json {
        output::print_json(&result);
    }

    Ok(())
}

fn open_reader(file_opt: Option<PathBuf>) -> Result<Box<dyn Read>, Box<dyn std::error::Error>> {
    match file_opt {
        Some(path) if path.to_string_lossy() == "-" => Ok(Box::new(io::stdin())),
        Some(path) => {
            let file = File::open(&path)
                .map_err(|e| format!("Failed to open file '{}': {e}", path.display()))?;
            Ok(Box::new(file))
        }
        None => Ok(Box::new(io::stdin())),
    }
}

async fn fetch_from_todoist_api(token: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let http = reqwest::Client::new();

    let projects_resp = http
        .get("https://api.todoist.com/rest/v2/projects")
        .bearer_auth(token)
        .send()
        .await?;

    if !projects_resp.status().is_success() {
        let err_body = projects_resp.text().await?;
        return Err(format!("Todoist API error fetching projects: {err_body}").into());
    }
    let projects: serde_json::Value = projects_resp.json().await?;

    let tasks_resp = http
        .get("https://api.todoist.com/rest/v2/tasks")
        .bearer_auth(token)
        .send()
        .await?;

    if !tasks_resp.status().is_success() {
        let err_body = tasks_resp.text().await?;
        return Err(format!("Todoist API error fetching tasks: {err_body}").into());
    }
    let tasks: serde_json::Value = tasks_resp.json().await?;

    let combined = serde_json::json!({
        "projects": projects,
        "tasks": tasks,
    });

    Ok(serde_json::to_vec(&combined)?)
}
