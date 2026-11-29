use colored::Colorize;
use nyd_sdk::{ProjectView, SyncResult, TaskView};
use serde::Serialize;

pub fn print_json<T: Serialize>(value: &T) {
    let s = serde_json::to_string_pretty(value).unwrap_or_else(|e| format!("{{\"error\": \"{e}\"}}"));
    println!("{s}");
}

pub fn print_task(task: &TaskView, is_json: bool) {
    if is_json {
        print_json(task);
        return;
    }

    let status_str = if task.is_completed {
        "[✓] completed".green().bold()
    } else {
        match task.status.as_str() {
            "in_progress" => "[~] in progress".yellow().bold(),
            "blocked" => "[!] blocked".red().bold(),
            _ => "[ ] todo".cyan().bold(),
        }
    };

    let pri_str = match task.priority {
        Some(1) => "P1 (Urgent)".red().bold(),
        Some(2) => "P2 (High)".yellow().bold(),
        Some(3) => "P3 (Medium)".blue(),
        Some(4) => "P4 (Low)".dimmed(),
        _ => "None".dimmed(),
    };

    println!("{}", "─".repeat(60).dimmed());
    println!("{}: {}", "Task ID".bold(), task.id.cyan());
    println!("{}:    {}", "Title".bold(), task.title.bold());
    println!("{}:   {}", "Status".bold(), status_str);
    println!("{}: {}", "Priority".bold(), pri_str);

    if let Some(ref proj) = task.project_id {
        println!("{}:  {}", "Project".bold(), proj);
    }
    if let Some(ref due) = task.due_date {
        println!("{}:      {}", "Due".bold(), due.magenta());
    } else if let Some(ref due) = task.due {
        println!("{}:      {}", "Due".bold(), due.date.magenta());
    }
    if let Some(ref deadline) = task.deadline {
        println!("{}: {}", "Deadline".bold(), deadline.date.red());
    }
    if let Some(ref duration) = task.duration {
        println!("{}: {}", "Duration".bold(), format!("{} {}", duration.amount, duration.unit));
    }
    if !task.labels.is_empty() {
        println!("{}:   {}", "Labels".bold(), task.labels.join(", ").yellow());
    }
    if !task.description.is_empty() {
        println!("\n{}:\n  {}", "Description".bold(), task.description.replace('\n', "\n  "));
    }
    println!("{}", "─".repeat(60).dimmed());
}

pub fn print_tasks(tasks: &[TaskView], is_json: bool) {
    if is_json {
        print_json(&tasks);
        return;
    }

    if tasks.is_empty() {
        println!("{}", "No tasks found.".dimmed());
        return;
    }

    println!(
        "{:<5} {:<10} {:<6} {:<16} {:<12} {}",
        "STAT".bold(),
        "ID".bold(),
        "PRI".bold(),
        "PROJECT".bold(),
        "DUE".bold(),
        "TITLE".bold()
    );
    println!("{}", "─".repeat(78).dimmed());

    for task in tasks {
        let stat = if task.is_completed {
            "[✓]".green()
        } else if task.status == "in_progress" {
            "[~]".yellow()
        } else {
            "[ ]".cyan()
        };

        let short_id = if task.id.len() >= 8 {
            &task.id[..8]
        } else {
            &task.id
        };

        let pri = match task.priority {
            Some(1) => "P1".red().bold(),
            Some(2) => "P2".yellow().bold(),
            Some(3) => "P3".blue(),
            Some(4) => "P4".dimmed(),
            _ => "  ".normal(),
        };

        let proj = task
            .project_id
            .as_deref()
            .map(|p| if p.len() >= 14 { &p[..14] } else { p })
            .unwrap_or("-");

        let due = task
            .due_date
            .as_deref()
            .or_else(|| task.due.as_ref().map(|d| d.date.as_str()))
            .unwrap_or("-");

        let title = if task.is_completed {
            task.title.dimmed()
        } else {
            task.title.normal()
        };

        println!(
            "{:<5} {:<10} {:<6} {:<16} {:<12} {}",
            stat,
            short_id.dimmed(),
            pri,
            proj.dimmed(),
            due.magenta(),
            title
        );
    }
}

pub fn print_project(project: &ProjectView, is_json: bool) {
    if is_json {
        print_json(project);
        return;
    }

    println!("{}", "─".repeat(50).dimmed());
    println!("{}: {}", "Project ID".bold(), project.id.cyan());
    println!("{}:       {}", "Name".bold(), project.name.bold());
    println!("{}:     {}", "Status".bold(), project.status);
    if let Some(ref p) = project.effective_parent_id {
        println!("{}:     {}", "Parent".bold(), p);
    }
    if !project.description.is_empty() {
        println!("{}:\n  {}", "Description".bold(), project.description.replace('\n', "\n  "));
    }
    println!("{}", "─".repeat(50).dimmed());
}

pub fn print_projects(projects: &[ProjectView], is_json: bool) {
    if is_json {
        print_json(&projects);
        return;
    }

    if projects.is_empty() {
        println!("{}", "No projects found.".dimmed());
        return;
    }

    println!(
        "{:<10} {:<10} {:<24} {}",
        "ID".bold(),
        "STATUS".bold(),
        "NAME".bold(),
        "DESCRIPTION".bold()
    );
    println!("{}", "─".repeat(70).dimmed());

    for proj in projects {
        let short_id = if proj.id.len() >= 8 {
            &proj.id[..8]
        } else {
            &proj.id
        };

        let desc = if proj.description.len() > 30 {
            format!("{}...", &proj.description[..27])
        } else {
            proj.description.clone()
        };

        println!(
            "{:<10} {:<10} {:<24} {}",
            short_id.dimmed(),
            proj.status.cyan(),
            proj.name.bold(),
            desc.dimmed()
        );
    }
}

pub fn print_sync_result(result: &SyncResult, is_json: bool) {
    if is_json {
        print_json(result);
        return;
    }

    println!("{}", "✓ Synchronization complete".green().bold());
    println!("  {}:  {}", "Workspace".dimmed(), result.workspace_id);
    println!("  {}:   {}", "Sequence".dimmed(), result.last_seen_workspace_seq);
    println!("  {}:     {}", "Active".dimmed(), result.active_documents_count);
    println!("  {}:       {}", "Sent".dimmed(), result.frames_sent);
    println!("  {}:   {}", "Received".dimmed(), result.frames_received);
}

#[allow(dead_code)]
pub fn print_info(msg: &str, is_json: bool) {
    if is_json {
        print_json(&serde_json::json!({ "info": msg }));
    } else {
        println!("{}", msg);
    }
}

#[allow(dead_code)]
pub fn print_success(msg: &str, is_json: bool) {
    if is_json {
        print_json(&serde_json::json!({ "status": "ok", "message": msg }));
    } else {
        println!("{} {}", "✓".green().bold(), msg);
    }
}

pub fn print_error(msg: &str, is_json: bool) {
    if is_json {
        eprintln!("{}", serde_json::json!({ "error": msg }));
    } else {
        eprintln!("{} {}", "✗ Error:".red().bold(), msg);
    }
}
