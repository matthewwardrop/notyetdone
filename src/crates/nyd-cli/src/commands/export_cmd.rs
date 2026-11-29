use colored::Colorize;
use nyd_sdk::NydClient;
use std::fs::File;
use std::io;

use crate::cli::ExportAction;
use crate::output;
use crate::plugins::{ExportContext, PluginRegistry};

pub fn handle_export(
    action: ExportAction,
    client: &NydClient,
    workspace_id: &str,
    is_json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let registry = PluginRegistry::new();

    let (format_name, file_opt, project_opt, all) = match action {
        ExportAction::Json {
            file,
            project,
            all,
        } => ("json", file, project, all),

        ExportAction::Todoist {
            file,
            project,
            all,
        } => ("todoist", file, project, all),
    };

    let exporter = registry
        .get_exporter(format_name)
        .ok_or_else(|| format!("Unknown export format '{format_name}'"))?;

    let target_project_id = if let Some(p) = project_opt {
        Some(client.resolve_project_id(workspace_id.to_string(), p)?)
    } else {
        None
    };

    let ctx = ExportContext {
        store: client,
        workspace_id,
        project_id: target_project_id,
        include_completed: all,
    };

    let is_stdout = file_opt.as_ref().map(|p| p.to_string_lossy() == "-").unwrap_or(true);

    if is_stdout {
        let mut stdout = io::stdout().lock();
        let _ = exporter
            .export(&mut stdout, &ctx)
            .map_err(|e| -> Box<dyn std::error::Error> { e })?;
    } else {
        let path = file_opt.unwrap();
        let mut file = File::create(&path)
            .map_err(|e| format!("Failed to create export file '{}': {e}", path.display()))?;
        let res = exporter
            .export(&mut file, &ctx)
            .map_err(|e| -> Box<dyn std::error::Error> { e })?;

        if is_json {
            output::print_json(&res);
        } else {
            println!(
                "{} Exported to {}: {} tasks, {} projects written to {}",
                "✓".green().bold(),
                res.format.bold(),
                res.tasks_exported.to_string().cyan(),
                res.projects_exported.to_string().cyan(),
                path.display().to_string().dimmed()
            );
        }
    }

    Ok(())
}
