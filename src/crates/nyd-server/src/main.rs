use std::sync::Arc;
use nyd_server::{
    resolve_db_path, run_server, ServerStore, WorkspaceRole,
};
use nyd_core::UpdateTaskInput;

fn print_help() {
    println!(
        "\x1b[1mNotYetDone (nyd)\x1b[0m - Modern multi-user local-first task manager & sync engine

\x1b[1;33mUSAGE:\x1b[0m
    nyd [COMMAND] [OPTIONS]
    nyd [OPTIONS]               (starts NotYetDone server)

\x1b[1;33mCORE COMMANDS:\x1b[0m
    \x1b[1;32mserve, server\x1b[0m             Start the NotYetDone server with web UI, REST API, & WebSocket sync
    \x1b[1;32mstatus, info\x1b[0m              Show database statistics, user count, and workspace stats
    \x1b[1;32mlist, ls, tasks\x1b[0m           List tasks in workspace (active or all)
    \x1b[1;32madd <TITLE>\x1b[0m               Add a new task to workspace
    \x1b[1;32mdone, complete <ID>\x1b[0m       Mark a task as completed (by full ID or prefix)
    \x1b[1;32mdelete, rm <ID>\x1b[0m           Delete a task from workspace
    \x1b[1;32mworkspaces, ws\x1b[0m            List workspaces
    \x1b[1;32mmembers [WS_ID]\x1b[0m           List members and roles of a workspace
    \x1b[1;32minvite [WS_ID] <USER> [ROLE]\x1b[0m
                                Invite/add a user (username or email) to workspace
    \x1b[1;32musers\x1b[0m                     List registered users
    \x1b[1;32mversion, -V, --version\x1b[0m    Show version information

\x1b[1;33mSERVER OPTIONS (for 'nyd serve' or 'nyd'):\x1b[0m
    \x1b[36m--bind <ADDR>\x1b[0m              Bind address (default: 0.0.0.0:4000 or $NYD_BIND_ADDR)
    \x1b[36m--port <PORT>\x1b[0m              Port shortcut (e.g. --port 4000)
    \x1b[36m--db <PATH_OR_URL>\x1b[0m        Database file or sqlite:///postgres:// URL (default: nyd.db or $NYD_DB_URL)
    \x1b[36m--no-ui\x1b[0m                    Disable serving the bundled Web UI
    \x1b[36m--enable-graphiql\x1b[0m          Enable GraphiQL playground at /graphiql
    \x1b[36m--disable-registration\x1b[0m     Disable public account self-registration

\x1b[1;33mTASK OPTIONS:\x1b[0m
    \x1b[36m-w, --workspace <NAME|ID>\x1b[0m  Target workspace (defaults to active workspace)
    \x1b[36m-u, --user <USERNAME|ID>\x1b[0m   Actor user (defaults to primary admin/user)
    \x1b[36m-d, --desc <TEXT>\x1b[0m          Task description
    \x1b[36m-p, --priority <1-4>\x1b[0m       Task priority (1=Urgent/Red, 2=High, 3=Medium, 4=Normal)
    \x1b[36m--due <STRING>\x1b[0m             Due date string (e.g. 'today', 'tomorrow', '2026-11-20')
    \x1b[36m-a, --all\x1b[0m                  Include completed tasks in 'nyd list'
"
    );
}

fn print_version() {
    println!("NotYetDone (nyd) v{}", env!("CARGO_PKG_VERSION"));
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");

    match cmd {
        "-h" | "--help" | "help" => {
            print_help();
            return Ok(());
        }
        "-V" | "--version" | "version" => {
            print_version();
            return Ok(());
        }
        _ => {}
    }

    let db_path = resolve_db_path(&args);

    if cmd.is_empty()
        || cmd == "serve"
        || cmd == "server"
        || cmd.starts_with("--")
        || cmd.starts_with('-')
    {
        return run_server(&args, &db_path).await;
    }

    let store = Arc::new(ServerStore::open(&db_path)?);

    match cmd {
        "status" | "info" => {
            cmd_status(&store, &db_path)?;
        }
        "list" | "ls" | "tasks" | "task" => {
            cmd_list(&store, &args[2..])?;
        }
        "add" => {
            cmd_add(&store, &args[2..])?;
        }
        "done" | "complete" => {
            cmd_done(&store, &args[2..])?;
        }
        "delete" | "del" | "rm" => {
            cmd_delete(&store, &args[2..])?;
        }
        "workspaces" | "workspace" | "ws" => {
            cmd_workspaces(&store, &args[2..])?;
        }
        "members" => {
            cmd_members(&store, &args[2..])?;
        }
        "invite" => {
            cmd_invite(&store, &args[2..])?;
        }
        "users" | "user" => {
            cmd_users(&store, &args[2..])?;
        }
        unknown => {
            eprintln!("\x1b[31mUnknown command:\x1b[0m '{}'", unknown);
            println!("Run 'nyd --help' for available commands.");
            std::process::exit(1);
        }
    }

    Ok(())
}

fn cmd_status(store: &ServerStore, db_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (user_count, ws_count, open_tasks, completed_tasks) = store.get_status_counts()?;
    let allow_reg = store.is_registration_allowed().unwrap_or(true);

    println!("\x1b[1;34m=== NotYetDone (nyd) System Status ===\x1b[0m");
    println!("  Database:             \x1b[1m{db_path}\x1b[0m");
    println!("  Registered Users:     {user_count}");
    println!("  Workspaces:           {ws_count}");
    println!("  Open Tasks:           \x1b[1;32m{open_tasks}\x1b[0m");
    println!("  Completed Tasks:      {completed_tasks}");
    println!(
        "  Public Registration:  {}",
        if allow_reg {
            "\x1b[32mEnabled\x1b[0m"
        } else {
            "\x1b[33mDisabled (Admin invite only)\x1b[0m"
        }
    );
    Ok(())
}

fn cmd_list(store: &ServerStore, sub_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut requested_ws: Option<&str> = None;
    let mut requested_user: Option<&str> = None;
    let mut show_all = false;

    let mut i = 0;
    while i < sub_args.len() {
        match sub_args[i].as_str() {
            "-w" | "--workspace" if i + 1 < sub_args.len() => {
                requested_ws = Some(&sub_args[i + 1]);
                i += 1;
            }
            "-u" | "--user" if i + 1 < sub_args.len() => {
                requested_user = Some(&sub_args[i + 1]);
                i += 1;
            }
            "-a" | "--all" => {
                show_all = true;
            }
            _ => {}
        }
        i += 1;
    }

    let (actor_id, actor_name) = store.resolve_cli_actor(requested_user).map_err(|e| e.to_string())?;
    let (ws_id, ws_name) = store.resolve_cli_workspace(actor_id, requested_ws).map_err(|e| e.to_string())?;

    let all_tasks = store.list_tasks(actor_id, ws_id)?;
    let tasks: Vec<_> = all_tasks.into_iter().filter(|t| show_all || !t.is_completed).collect();

    println!(
        "\x1b[1mWorkspace: {}\x1b[0m (\x1b[36m@{}\x1b[0m) - {} task(s)",
        ws_name,
        actor_name,
        tasks.len()
    );

    if tasks.is_empty() {
        println!("  \x1b[90m(No tasks found. Use 'nyd add \"Task title\"' to create one.)\x1b[0m");
        return Ok(());
    }

    for t in tasks {
        let check = if t.is_completed {
            "\x1b[32m[✓]\x1b[0m"
        } else {
            "\x1b[90m[ ]\x1b[0m"
        };
        let p_badge = match t.priority {
            Some(1) => "\x1b[1;31mP1\x1b[0m",
            Some(2) => "\x1b[1;33mP2\x1b[0m",
            Some(3) => "\x1b[1;34mP3\x1b[0m",
            _ => "\x1b[90mP4\x1b[0m",
        };
        let due_part = if let Some(due) = t.due {
            let str_val = due.string.unwrap_or(due.date);
            format!(" \x1b[35m(due: {})\x1b[0m", str_val)
        } else if let Some(d) = t.due_date {
            format!(" \x1b[35m(due: {})\x1b[0m", d)
        } else {
            String::new()
        };
        let desc_part = if !t.description.is_empty() {
            let first_line = t.description.lines().next().unwrap_or("");
            format!(" \x1b[90m- {}\x1b[0m", first_line)
        } else {
            String::new()
        };
        let id_prefix = if t.id.len() >= 8 { &t.id[..8] } else { &t.id };

        println!(
            "  {check} \x1b[36m{id_prefix}\x1b[0m {p_badge} {}{due_part}{desc_part}",
            t.title
        );
    }
    Ok(())
}

fn cmd_add(store: &ServerStore, sub_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if sub_args.is_empty() {
        eprintln!("\x1b[31mError:\x1b[0m Missing task title.");
        println!("Usage: nyd add <TITLE> [-d <DESC>] [-p <1-4>] [--due <DATE>] [-w <WORKSPACE>]");
        std::process::exit(1);
    }

    let mut title = String::new();
    let mut description = String::new();
    let mut priority: Option<i16> = None;
    let mut due: Option<String> = None;
    let mut requested_ws: Option<&str> = None;
    let mut requested_user: Option<&str> = None;

    let mut i = 0;
    while i < sub_args.len() {
        match sub_args[i].as_str() {
            "-d" | "--desc" | "--description" if i + 1 < sub_args.len() => {
                description = sub_args[i + 1].clone();
                i += 1;
            }
            "-p" | "--priority" if i + 1 < sub_args.len() => {
                priority = sub_args[i + 1].parse().ok();
                i += 1;
            }
            "--due" if i + 1 < sub_args.len() => {
                due = Some(sub_args[i + 1].clone());
                i += 1;
            }
            "-w" | "--workspace" if i + 1 < sub_args.len() => {
                requested_ws = Some(&sub_args[i + 1]);
                i += 1;
            }
            "-u" | "--user" if i + 1 < sub_args.len() => {
                requested_user = Some(&sub_args[i + 1]);
                i += 1;
            }
            s if title.is_empty() => {
                title = s.to_string();
            }
            s => {
                title.push(' ');
                title.push_str(s);
            }
        }
        i += 1;
    }

    if title.trim().is_empty() {
        eprintln!("\x1b[31mError:\x1b[0m Task title cannot be empty.");
        std::process::exit(1);
    }

    let (actor_id, _) = store.resolve_cli_actor(requested_user).map_err(|e| e.to_string())?;
    let (ws_id, ws_name) = store.resolve_cli_workspace(actor_id, requested_ws).map_err(|e| e.to_string())?;

    let created = store.command_create_task_full(
        actor_id,
        ws_id,
        None,
        None,
        None,
        &title,
        &description,
        priority,
    )?;

    if let Some(d) = due {
        let _ = store.command_update_task(
            actor_id,
            UpdateTaskInput {
                workspace_id: ws_id.to_string(),
                task_id: created.id.clone(),
                due: Some(nyd_core::TaskDueView {
                    date: d.clone(),
                    string: Some(d),
                    datetime: None,
                    timezone: None,
                    lang: Some("en".into()),
                    is_recurring: false,
                }),
                ..Default::default()
            },
        );
    }

    let id_prefix = if created.id.len() >= 8 { &created.id[..8] } else { &created.id };
    println!(
        "\x1b[1;32m✓ Task created:\x1b[0m \"{}\" (ID: \x1b[36m{}\x1b[0m, Workspace: \x1b[1m{}\x1b[0m)",
        created.title,
        id_prefix,
        ws_name
    );
    Ok(())
}

fn cmd_done(store: &ServerStore, sub_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if sub_args.is_empty() {
        eprintln!("\x1b[31mError:\x1b[0m Missing task ID.");
        println!("Usage: nyd done <TASK_ID_OR_PREFIX>");
        std::process::exit(1);
    }
    let target = &sub_args[0];
    let (task_id, ws_id, title) = store.resolve_task_id(target).map_err(|e| e.to_string())?;
    let (actor_id, _) = store.resolve_cli_actor(None).map_err(|e| e.to_string())?;

    store.command_update_task(
        actor_id,
        UpdateTaskInput {
            workspace_id: ws_id.to_string(),
            task_id: task_id.to_string(),
            status: Some("completed".into()),
            is_completed: Some(true),
            ..Default::default()
        },
    )?;

    let id_prefix = &task_id.to_string()[..8];
    println!(
        "\x1b[1;32m✓ Completed task:\x1b[0m \x1b[36m{}\x1b[0m \"{}\"",
        id_prefix,
        title
    );
    Ok(())
}

fn cmd_delete(store: &ServerStore, sub_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if sub_args.is_empty() {
        eprintln!("\x1b[31mError:\x1b[0m Missing task ID.");
        println!("Usage: nyd delete <TASK_ID_OR_PREFIX>");
        std::process::exit(1);
    }
    let target = &sub_args[0];
    let (task_id, ws_id, title) = store.resolve_task_id(target).map_err(|e| e.to_string())?;
    let (actor_id, _) = store.resolve_cli_actor(None).map_err(|e| e.to_string())?;

    store.command_delete_task(actor_id, ws_id, task_id, None)?;
    let id_prefix = &task_id.to_string()[..8];
    println!(
        "\x1b[1;31m✓ Deleted task:\x1b[0m \x1b[36m{}\x1b[0m \"{}\"",
        id_prefix,
        title
    );
    Ok(())
}

fn cmd_workspaces(store: &ServerStore, sub_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(sub) = sub_args.get(0) {
        if sub == "create" || sub == "new" || sub == "add" {
            let name = sub_args.get(1).map(|s| s.as_str()).unwrap_or("").trim();
            if name.is_empty() {
                eprintln!("\x1b[31mError:\x1b[0m Workspace name cannot be empty.");
                println!("Usage: nyd ws create <NAME>");
                std::process::exit(1);
            }
            let (actor_id, _) = store.resolve_cli_actor(None).map_err(|e| e.to_string())?;
            let wid = store.create_workspace(actor_id, name)?;
            println!("\x1b[1;32m✓ Workspace created:\x1b[0m \"{name}\" (ID: \x1b[36m{wid}\x1b[0m)");
            return Ok(());
        }
    }

    let rows = store.list_all_workspaces_with_counts()?;
    println!("\x1b[1m=== Workspaces ({}) ===\x1b[0m", rows.len());
    for (id, name, members) in rows {
        println!("  - \x1b[1m{name}\x1b[0m (\x1b[36m{id}\x1b[0m) • {members} member(s)");
    }
    Ok(())
}

fn cmd_members(store: &ServerStore, sub_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let requested_ws = sub_args.get(0).map(|s| s.as_str());
    let (actor_id, _) = store.resolve_cli_actor(None).map_err(|e| e.to_string())?;
    let (ws_id, ws_name) = store.resolve_cli_workspace(actor_id, requested_ws).map_err(|e| e.to_string())?;

    let members = store.list_workspace_members_detail(actor_id, ws_id)?;
    println!(
        "\x1b[1mMembers of \"{}\" ({}) ===\x1b[0m",
        ws_name,
        members.len()
    );
    for m in members {
        let role_color = match m.role {
            WorkspaceRole::Owner => "\x1b[1;35mOwner\x1b[0m",
            WorkspaceRole::Admin => "\x1b[1;34mAdmin\x1b[0m",
            WorkspaceRole::Editor => "\x1b[1;36mEditor\x1b[0m",
            WorkspaceRole::Viewer => "\x1b[90mViewer\x1b[0m",
        };
        let email_info = m.email.map(|e| format!(" <{e}>")).unwrap_or_default();
        println!(
            "  • \x1b[1m{}\x1b[0m (@{}){} [{role_color}]",
            m.display_name, m.username, email_info
        );
    }
    Ok(())
}

fn cmd_invite(store: &ServerStore, sub_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if sub_args.is_empty() {
        eprintln!("\x1b[31mError:\x1b[0m Missing user identifier to invite.");
        println!("Usage: nyd invite [WORKSPACE_ID] <USERNAME_OR_EMAIL> [ROLE]");
        std::process::exit(1);
    }

    let (actor_id, _) = store.resolve_cli_actor(None).map_err(|e| e.to_string())?;

    let (ws_id, ws_name, ident, role_str) = if sub_args.len() == 1 {
        let (wid, wname) = store.resolve_cli_workspace(actor_id, None).map_err(|e| e.to_string())?;
        (wid, wname, sub_args[0].as_str(), "editor")
    } else if sub_args.len() == 2 {
        if let Ok((wid, wname)) = store.resolve_cli_workspace(actor_id, Some(&sub_args[0])) {
            (wid, wname, sub_args[1].as_str(), "editor")
        } else {
            let (wid, wname) = store.resolve_cli_workspace(actor_id, None).map_err(|e| e.to_string())?;
            (wid, wname, sub_args[0].as_str(), sub_args[1].as_str())
        }
    } else {
        let (wid, wname) = store.resolve_cli_workspace(actor_id, Some(&sub_args[0])).map_err(|e| e.to_string())?;
        (wid, wname, sub_args[1].as_str(), sub_args[2].as_str())
    };

    let role = WorkspaceRole::parse(role_str)?;
    let detail = store.invite_workspace_member(actor_id, ws_id, ident, role)?;
    println!(
        "\x1b[1;32m✓ Invited:\x1b[0m @{} ({}) as \x1b[1m{}\x1b[0m to workspace \"{}\"",
        detail.username, detail.display_name, detail.role.as_str(), ws_name
    );
    Ok(())
}

fn cmd_users(store: &ServerStore, _sub_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let (actor_id, _) = store.resolve_cli_actor(None).map_err(|e| e.to_string())?;
    let users = store.list_all_users(actor_id)?;
    println!("\x1b[1m=== Registered Users ({}) ===\x1b[0m", users.len());
    for u in users {
        let badge = if u.is_admin {
            "\x1b[1;35m[Admin]\x1b[0m"
        } else {
            "\x1b[90m[User]\x1b[0m"
        };
        let status = if u.is_active {
            "\x1b[32mActive\x1b[0m"
        } else {
            "\x1b[31mSuspended\x1b[0m"
        };
        let email = u.email.map(|e| format!(" <{e}>")).unwrap_or_default();
        println!(
            "  • \x1b[1m{}\x1b[0m (@{}){} {} ({})",
            u.display_name, u.username, email, badge, status
        );
    }
    Ok(())
}
