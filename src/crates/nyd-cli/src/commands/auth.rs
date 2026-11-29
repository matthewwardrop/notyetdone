use colored::Colorize;

use crate::cli::AuthAction;
use crate::config::CliConfig;
use crate::output;
use crate::remote::RemoteClient;

pub async fn handle_auth(
    action: AuthAction,
    mut config: CliConfig,
    server_flag: Option<&str>,
    is_json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        AuthAction::Login {
            username,
            password,
            server,
        } => {
            let server_url = server
                .as_deref()
                .or(server_flag)
                .or(config.server_url.as_deref())
                .unwrap_or("http://localhost:4000");

            let remote = RemoteClient::new(server_url, None);
            let resp = remote.login(&username, &password).await?;

            config.server_url = Some(server_url.trim_end_matches('/').to_string());
            if let Some(tok) = resp.api_token {
                config.token = Some(tok);
            }
            config.user_id = Some(resp.user.id.clone());
            config.workspace_id = Some(resp.default_workspace.id.clone());
            config.save()?;

            if is_json {
                output::print_json(&serde_json::json!({
                    "status": "ok",
                    "user": resp.user,
                    "default_workspace": resp.default_workspace,
                }));
            } else {
                println!(
                    "{} Logged in as {} ({})",
                    "✓".green().bold(),
                    resp.user.display_name.bold(),
                    resp.user.username.cyan()
                );
                println!(
                    "  Default workspace: {} ({})",
                    resp.default_workspace.name.bold(),
                    resp.default_workspace.id.dimmed()
                );
                println!("  Credentials saved to {}", CliConfig::config_path().display());
            }
        }

        AuthAction::Register {
            username,
            password,
            name,
            email,
            server,
        } => {
            let server_url = server
                .as_deref()
                .or(server_flag)
                .or(config.server_url.as_deref())
                .unwrap_or("http://localhost:4000");

            let remote = RemoteClient::new(server_url, None);
            let resp = remote
                .register(&username, &password, name.as_deref(), email.as_deref())
                .await?;

            config.server_url = Some(server_url.trim_end_matches('/').to_string());
            if let Some(tok) = resp.api_token {
                config.token = Some(tok);
            }
            config.user_id = Some(resp.user.id.clone());
            config.workspace_id = Some(resp.default_workspace.id.clone());
            config.save()?;

            if is_json {
                output::print_json(&serde_json::json!({
                    "status": "ok",
                    "user": resp.user,
                    "default_workspace": resp.default_workspace,
                }));
            } else {
                println!(
                    "{} Registered account {} ({})",
                    "✓".green().bold(),
                    resp.user.display_name.bold(),
                    resp.user.username.cyan()
                );
                println!(
                    "  Default workspace: {} ({})",
                    resp.default_workspace.name.bold(),
                    resp.default_workspace.id.dimmed()
                );
                println!("  Credentials saved to {}", CliConfig::config_path().display());
            }
        }

        AuthAction::Status => {
            let server_url = config.resolve_server_url(server_flag);
            let token = config.token.clone();
            let user_id = config.user_id.clone();

            if is_json {
                output::print_json(&serde_json::json!({
                    "server_url": server_url,
                    "is_authenticated": token.is_some(),
                    "user_id": user_id,
                    "workspace_id": config.workspace_id,
                }));
            } else {
                println!("{}", "Remote Authentication Status:".bold());
                println!("{}", "─".repeat(50).dimmed());
                println!("{}: {}", "Server".bold(), server_url.as_deref().unwrap_or("<none>"));
                println!("{}: {}", "Authenticated".bold(), if token.is_some() { "Yes".green() } else { "No".red() });
                if let Some(u) = user_id {
                    println!("{}:    {}", "User ID".bold(), u);
                }
                if let Some(w) = config.workspace_id {
                    println!("{}: {}", "Workspace".bold(), w);
                }
                println!("{}", "─".repeat(50).dimmed());
            }
        }
    }

    Ok(())
}
