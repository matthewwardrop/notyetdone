use colored::Colorize;

use crate::cli::ConfigAction;
use crate::config::CliConfig;
use crate::output;

pub fn handle_config(
    action: ConfigAction,
    mut config: CliConfig,
    is_json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ConfigAction::Show => {
            if is_json {
                output::print_json(&serde_json::json!({
                    "config_file": CliConfig::config_path().to_string_lossy(),
                    "default_db_file": CliConfig::default_db_path().to_string_lossy(),
                    "settings": config,
                }));
            } else {
                println!("{}", "NotYetDone Client Configuration:".bold());
                println!("{}", "─".repeat(50).dimmed());
                println!("{}: {}", "Config file".dimmed(), CliConfig::config_path().display());
                println!("{}:     {}", "Server URL".bold(), config.server_url.as_deref().unwrap_or("<not configured>"));
                println!("{}:          {}", "Token".bold(), if config.token.is_some() { "<configured>".green() } else { "<not set>".dimmed() });
                println!("{}:   {}", "Workspace ID".bold(), config.workspace_id.as_deref().unwrap_or("<default>"));
                println!("{}:        {}", "User ID".bold(), config.user_id.as_deref().unwrap_or("<default>"));
                println!("{}:        {}", "DB Path".bold(), config.db_path.as_deref().unwrap_or_else(|| "<default>"));
                println!("{}", "─".repeat(50).dimmed());
            }
        }

        ConfigAction::Get { key } => {
            let val = match key.to_lowercase().as_str() {
                "server_url" | "server" => config.server_url,
                "token" => config.token,
                "workspace_id" | "workspace" => config.workspace_id,
                "user_id" | "user" => config.user_id,
                "db_path" | "db" => config.db_path,
                other => return Err(format!("Unknown configuration key '{other}'").into()),
            };

            if is_json {
                output::print_json(&serde_json::json!({
                    "key": key,
                    "value": val,
                }));
            } else {
                println!("{}", val.unwrap_or_default());
            }
        }

        ConfigAction::Set { key, value } => {
            let clean_val = if value.trim().is_empty() || value == "none" || value == "null" {
                None
            } else {
                Some(value.trim().to_string())
            };

            match key.to_lowercase().as_str() {
                "server_url" | "server" => config.server_url = clean_val,
                "token" => config.token = clean_val,
                "workspace_id" | "workspace" => config.workspace_id = clean_val,
                "user_id" | "user" => config.user_id = clean_val,
                "db_path" | "db" => config.db_path = clean_val,
                other => return Err(format!("Unknown configuration key '{other}'").into()),
            }

            config.save()?;

            if is_json {
                output::print_json(&serde_json::json!({
                    "status": "ok",
                    "updated_key": key,
                }));
            } else {
                println!("{} Set {} = {:?}", "✓".green().bold(), key, config);
            }
        }
    }

    Ok(())
}
