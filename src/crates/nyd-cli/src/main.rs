mod cli;
mod commands;
mod config;
mod output;
mod plugins;
mod remote;
#[cfg(feature = "server")]
mod serve_local;
mod sync;

use clap::Parser;
use cli::{Cli, Command};
use config::CliConfig;
use nyd_sdk::NydClient;
use std::fs;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let config = CliConfig::load();
    let is_json = cli.json;

    if let Err(e) = run(cli, config).await {
        output::print_error(&e.to_string(), is_json);
        std::process::exit(1);
    }
}

async fn run(cli: Cli, config: CliConfig) -> Result<(), Box<dyn std::error::Error>> {
    let is_json = cli.json;

    // Direct dispatch for webui command
    #[allow(unused_variables)]
    if let Command::Webui(webui_args) = cli.command {
        #[cfg(feature = "server")]
        {
            let db_path = config.resolve_db_path(cli.db.as_deref());
            if let Some(parent) = db_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let user_id = config.resolve_user_id();
            let workspace_id = config.resolve_workspace_id(cli.workspace.as_deref());
            let client = NydClient::open(db_path.to_string_lossy().to_string(), user_id)?;
            let mut args = webui_args.args;
            args.push("--bind".to_string());
            args.push(webui_args.bind);
            serve_local::run_local_serve(
                &args,
                &config,
                &db_path,
                &workspace_id,
                client,
            )
            .await?;
            return Ok(());
        }
        #[cfg(not(feature = "server"))]
        {
            return Err("Web UI (server) feature is not enabled in this build of nyd".into());
        }
    }

    // Direct dispatch for config and auth
    match cli.command {
        Command::Config(cfg) => {
            return commands::config_cmd::handle_config(cfg.action, config, is_json);
        }
        Command::Auth(auth) => {
            return commands::auth::handle_auth(
                auth.action,
                config,
                cli.server.as_deref(),
                cli.token.as_deref(),
                is_json,
            )
            .await;
        }
        _ => {}
    }

    // Prepare local database & client for offline operations
    let db_path = config.resolve_db_path(cli.db.as_deref());
    if let Some(parent) = db_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let user_id = config.resolve_user_id();
    let workspace_id = config.resolve_workspace_id(cli.workspace.as_deref());

    let client = NydClient::open(db_path.to_string_lossy().to_string(), user_id)?;

    match cli.command {
        Command::Task(t) => {
            commands::task::handle_task(
                t.action,
                &client,
                &config,
                cli.server.as_deref(),
                cli.token.as_deref(),
                &workspace_id,
                is_json,
            )
            .await?;
        }
        Command::Project(p) => {
            commands::project::handle_project(
                p.action,
                &client,
                &config,
                cli.server.as_deref(),
                cli.token.as_deref(),
                &workspace_id,
                is_json,
            )
            .await?;
        }
        Command::Workspace(w) => {
            commands::workspace::handle_workspace(
                w.action,
                &client,
                config,
                cli.server.as_deref(),
                cli.token.as_deref(),
                &workspace_id,
                is_json,
            )
            .await?;
        }
        Command::Import(imp) => {
            commands::import_cmd::handle_import(
                imp.action,
                &client,
                &config,
                cli.server.as_deref(),
                cli.token.as_deref(),
                &workspace_id,
                is_json,
            )
            .await?;
        }
        Command::Export(exp) => {
            commands::export_cmd::handle_export(
                exp.action,
                &client,
                &workspace_id,
                is_json,
            )?;
        }
        Command::Sync(s) => {
            let target_ws = s.workspace_id.as_deref().unwrap_or(&workspace_id);
            let ws_uuid = Uuid::parse_str(target_ws)?;
            let server_url = config
                .resolve_server_url(cli.server.as_deref())
                .ok_or("No remote server URL configured. Set with 'nyd config set server_url <URL>' or pass '--server <URL>'")?;
            let token = config.resolve_token(cli.token.as_deref());

            let result = sync::run_sync(&client, &server_url, token.as_deref(), ws_uuid).await?;
            output::print_sync_result(&result, is_json);
        }
        Command::Config(_) | Command::Auth(_) | Command::Webui(_) => unreachable!(),
    }

    Ok(())
}
