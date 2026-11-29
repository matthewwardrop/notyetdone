use colored::Colorize;
use nyd_sdk::NydClient;
use uuid::Uuid;

use crate::cli::WorkspaceAction;
use crate::config::CliConfig;
use crate::output;
use crate::remote::RemoteClient;

pub async fn handle_workspace(
    action: WorkspaceAction,
    client: &NydClient,
    mut config: CliConfig,
    server_flag: Option<&str>,
    token_flag: Option<&str>,
    current_ws_id: &str,
    is_json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let server_url = config.resolve_server_url(server_flag);
    let token = config.resolve_token(token_flag);

    match action {
        WorkspaceAction::List => {
            let mut remote_workspaces = Vec::new();
            if let Some(ref url) = server_url {
                if token.is_some() {
                    let remote = RemoteClient::new(url, token.as_deref());
                    if let Ok(list) = remote.list_workspaces().await {
                        remote_workspaces = list;
                    }
                }
            }

            let local_ws_ids = client.list_workspaces().unwrap_or_default();

            if is_json {
                output::print_json(&serde_json::json!({
                    "current": current_ws_id,
                    "remote_workspaces": remote_workspaces,
                    "local_workspace_ids": local_ws_ids,
                }));
                return Ok(());
            }

            println!("{}", "Workspaces:".bold());
            println!("{}", "─".repeat(60).dimmed());

            if !remote_workspaces.is_empty() {
                for ws in &remote_workspaces {
                    let is_active = ws.id == current_ws_id;
                    let marker = if is_active { "*".green().bold() } else { " ".normal() };
                    let role_str = ws.role.as_deref().unwrap_or("member");
                    println!(
                        "{} {:<38} {:<18} ({})",
                        marker,
                        ws.id.cyan(),
                        ws.name.bold(),
                        role_str.dimmed()
                    );
                }
            } else if !local_ws_ids.is_empty() {
                for id in &local_ws_ids {
                    let is_active = id == current_ws_id;
                    let marker = if is_active { "*".green().bold() } else { " ".normal() };
                    println!("{} {:<38} (local)", marker, id.cyan());
                }
            } else {
                let marker = "*".green().bold();
                println!("{} {:<38} (default local)", marker, current_ws_id.cyan());
            }
            println!("{}", "─".repeat(60).dimmed());
        }

        WorkspaceAction::Current => {
            if is_json {
                output::print_json(&serde_json::json!({
                    "current_workspace_id": current_ws_id,
                    "server_url": server_url,
                }));
            } else {
                println!("{}: {}", "Active Workspace ID".bold(), current_ws_id.cyan());
                if let Some(url) = server_url {
                    println!("{}:          {}", "Remote Server".bold(), url);
                }
            }
        }

        WorkspaceAction::Switch { id } => {
            let parsed = Uuid::parse_str(&id)?;
            config.workspace_id = Some(parsed.to_string());
            config.save()?;

            if is_json {
                output::print_json(&serde_json::json!({
                    "status": "ok",
                    "switched_to": parsed.to_string(),
                }));
            } else {
                println!("{} Switched active workspace to {}", "✓".green().bold(), parsed.to_string().cyan());
            }
        }

        WorkspaceAction::Create { name, sync: _ } => {
            let mut created_id = Uuid::new_v4().to_string();

            if let Some(ref url) = server_url {
                if token.is_some() {
                    let remote = RemoteClient::new(url, token.as_deref());
                    let res = remote.create_workspace(&name).await?;
                    created_id = res.id;
                }
            }

            config.workspace_id = Some(created_id.clone());
            config.save()?;

            if is_json {
                output::print_json(&serde_json::json!({
                    "status": "created",
                    "workspace_id": created_id,
                    "name": name,
                }));
            } else {
                println!(
                    "{} Created workspace \"{}\" ({}) and set as active",
                    "✓".green().bold(),
                    name.bold(),
                    created_id.cyan()
                );
            }
        }

        WorkspaceAction::Members { workspace_id } => {
            let target_ws = workspace_id.as_deref().unwrap_or(current_ws_id);
            let url = server_url.ok_or("Listing members requires a configured remote server (--server)")?;
            let tok = token.ok_or("Listing members requires authentication (--token)")?;

            let remote = RemoteClient::new(&url, Some(&tok));
            let members = remote.list_members(target_ws).await?;

            if is_json {
                output::print_json(&members);
            } else {
                println!("{}", format!("Members for Workspace {}:", target_ws).bold());
                println!("{}", "─".repeat(60).dimmed());
                for m in members {
                    let name = m.display_name.or(m.username).unwrap_or_else(|| m.user_id.clone());
                    println!("{:<24} {:<12} ({})", name.bold(), m.role.cyan(), m.user_id.dimmed());
                }
                println!("{}", "─".repeat(60).dimmed());
            }
        }

        WorkspaceAction::Invite { user, role, workspace_id } => {
            let target_ws = workspace_id.as_deref().unwrap_or(current_ws_id);
            let url = server_url.ok_or("Inviting members requires a configured remote server (--server)")?;
            let tok = token.ok_or("Inviting members requires authentication (--token)")?;

            let remote = RemoteClient::new(&url, Some(&tok));
            let res = remote.invite_member(target_ws, &user, &role).await?;

            if is_json {
                output::print_json(&res);
            } else {
                println!(
                    "{} Invited {} as {} to workspace {}",
                    "✓".green().bold(),
                    user.bold(),
                    role.cyan(),
                    target_ws.dimmed()
                );
            }
        }
    }

    Ok(())
}
