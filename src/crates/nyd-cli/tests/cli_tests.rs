use std::process::Command;
use uuid::Uuid;

fn nyd_bin() -> &'static str {
    env!("CARGO_BIN_EXE_nyd")
}

#[test]
fn test_cli_help() {
    let output = Command::new(nyd_bin())
        .arg("--help")
        .output()
        .expect("Failed to run nyd --help");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Modern local-first task manager and sync CLI"));
    assert!(stdout.contains("task"));
    assert!(stdout.contains("project"));
    assert!(stdout.contains("workspace"));
    assert!(stdout.contains("config"));
    assert!(stdout.contains("sync"));
}

#[test]
fn test_cli_task_crud_offline() {
    let test_id = Uuid::new_v4().to_string();
    let db_path = format!("/tmp/nyd_test_{test_id}.db");

    // 1. Create task
    let out = Command::new(nyd_bin())
        .args([
            "--db",
            &db_path,
            "task",
            "create",
            "Integration Task",
            "--desc",
            "Detailed notes",
            "--priority",
            "1",
            "--due",
            "today",
        ])
        .output()
        .expect("create task failed");
    assert!(out.status.success(), "create stderr: {}", String::from_utf8_lossy(&out.stderr));

    // 2. List tasks --json
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "--json", "task", "list"])
        .output()
        .expect("list tasks failed");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let tasks: Vec<serde_json::Value> = serde_json::from_str(&stdout).expect("valid json list");
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["title"], "Integration Task");
    assert_eq!(tasks[0]["priority"], 1);
    let task_id = tasks[0]["id"].as_str().unwrap().to_string();

    // 3. Get task
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "task", "get", &task_id[..8]])
        .output()
        .expect("get task failed");
    assert!(out.status.success());
    let stdout = output_str(&out);
    assert!(stdout.contains("Integration Task"));

    // 4. Update task
    let out = Command::new(nyd_bin())
        .args([
            "--db",
            &db_path,
            "task",
            "update",
            &task_id,
            "--title",
            "Updated Integration Task",
            "--priority",
            "2",
        ])
        .output()
        .expect("update task failed");
    assert!(out.status.success());

    // 5. Complete task
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "task", "complete", &task_id])
        .output()
        .expect("complete task failed");
    assert!(out.status.success());

    // Verify task is completed
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "--json", "task", "list", "-a"])
        .output()
        .expect("list all failed");
    let tasks: Vec<serde_json::Value> = serde_json::from_str(&output_str(&out)).unwrap();
    assert_eq!(tasks[0]["is_completed"], true);

    // 6. Uncomplete task
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "task", "uncomplete", &task_id])
        .output()
        .expect("uncomplete failed");
    assert!(out.status.success());

    // 7. Delete task
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "task", "delete", &task_id])
        .output()
        .expect("delete failed");
    assert!(out.status.success());

    // 8. Restore task
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "task", "restore", &task_id])
        .output()
        .expect("restore failed");
    assert!(out.status.success());

    // Clean up
    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn test_cli_project_crud_offline() {
    let test_id = Uuid::new_v4().to_string();
    let db_path = format!("/tmp/nyd_test_proj_{test_id}.db");

    // 1. Create project
    let out = Command::new(nyd_bin())
        .args([
            "--db",
            &db_path,
            "project",
            "create",
            "Backend Service",
            "--desc",
            "Rust microservice",
        ])
        .output()
        .expect("create project failed");
    assert!(out.status.success());

    // 2. List projects --json
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "--json", "project", "list"])
        .output()
        .expect("list projects failed");
    assert!(out.status.success());
    let projs: Vec<serde_json::Value> = serde_json::from_str(&output_str(&out)).unwrap();
    assert_eq!(projs.len(), 1);
    assert_eq!(projs[0]["name"], "Backend Service");
    let proj_id = projs[0]["id"].as_str().unwrap().to_string();

    // 3. Update project
    let out = Command::new(nyd_bin())
        .args([
            "--db",
            &db_path,
            "project",
            "update",
            &proj_id,
            "--name",
            "Renamed Service",
        ])
        .output()
        .expect("update project failed");
    assert!(out.status.success());

    // 4. Delete project
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "project", "delete", &proj_id])
        .output()
        .expect("delete project failed");
    assert!(out.status.success());

    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn test_cli_export_and_import_json() {
    let test_id = Uuid::new_v4().to_string();
    let db_path_1 = format!("/tmp/nyd_test_export_{test_id}.db");
    let db_path_2 = format!("/tmp/nyd_test_import_{test_id}.db");
    let export_file = format!("/tmp/nyd_backup_{test_id}.json");

    // 1. Create a project and task in db 1
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path_1, "project", "create", "Work Project"])
        .output()
        .expect("create project failed");
    assert!(out.status.success());

    let out = Command::new(nyd_bin())
        .args([
            "--db",
            &db_path_1,
            "task",
            "create",
            "Ship CLI Feature",
            "--desc",
            "Implement import/export",
            "--priority",
            "1",
            "--project",
            "Work Project",
        ])
        .output()
        .expect("create task failed");
    assert!(out.status.success());

    // 2. Export db 1 to json file
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path_1, "export", "json", "-o", &export_file])
        .output()
        .expect("export json failed");
    assert!(out.status.success(), "export stderr: {}", String::from_utf8_lossy(&out.stderr));

    // 3. Verify exported file exists and contains the task
    let file_content = std::fs::read_to_string(&export_file).expect("read export file");
    let json_data: serde_json::Value = serde_json::from_str(&file_content).expect("parse json");
    assert!(json_data.get("tasks").is_some());
    assert!(json_data.get("projects").is_some());
    let tasks = json_data["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["title"], "Ship CLI Feature");

    // 4. Import the json file into a fresh db 2
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path_2, "import", "json", &export_file])
        .output()
        .expect("import json failed");
    assert!(out.status.success(), "import stderr: {}", String::from_utf8_lossy(&out.stderr));

    // 5. Verify tasks and projects in db 2
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path_2, "--json", "task", "list"])
        .output()
        .expect("list imported tasks");
    assert!(out.status.success());
    let imported_tasks: Vec<serde_json::Value> = serde_json::from_str(&output_str(&out)).unwrap();
    assert_eq!(imported_tasks.len(), 1);
    assert_eq!(imported_tasks[0]["title"], "Ship CLI Feature");
    assert_eq!(imported_tasks[0]["priority"], 1);

    // Clean up
    let _ = std::fs::remove_file(&db_path_1);
    let _ = std::fs::remove_file(&db_path_2);
    let _ = std::fs::remove_file(&export_file);
}

#[test]
fn test_cli_import_and_export_todoist() {
    let test_id = Uuid::new_v4().to_string();
    let db_path = format!("/tmp/nyd_test_td_{test_id}.db");
    let td_sample_file = format!("/tmp/nyd_td_sample_{test_id}.json");
    let td_export_file = format!("/tmp/nyd_td_export_{test_id}.json");

    // 1. Create a mock Todoist export file
    let sample_td_json = serde_json::json!({
        "projects": [
            {
                "id": "td_proj_1",
                "name": "Side Projects",
                "color": "blue"
            }
        ],
        "items": [
            {
                "id": "td_task_1",
                "content": "Todoist Imported Task",
                "description": "Imported via plugin",
                "priority": 4, // In Todoist, 4 is urgent (p1 in NYD)
                "project_id": "td_proj_1",
                "checked": false
            },
            {
                "id": "td_task_2",
                "content": "Normal Priority Task",
                "priority": 1, // In Todoist, 1 is normal (p4 in NYD)
                "checked": false
            }
        ]
    });
    std::fs::write(&td_sample_file, sample_td_json.to_string()).unwrap();

    // 2. Import into empty DB
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "import", "todoist", &td_sample_file])
        .output()
        .expect("import todoist failed");
    assert!(out.status.success(), "import stderr: {}", String::from_utf8_lossy(&out.stderr));

    // 3. Verify tasks imported with converted priorities
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "--json", "task", "list"])
        .output()
        .expect("list imported tasks");
    assert!(out.status.success());
    let tasks: Vec<serde_json::Value> = serde_json::from_str(&output_str(&out)).unwrap();
    assert_eq!(tasks.len(), 2);

    let urgent_task = tasks.iter().find(|t| t["title"] == "Todoist Imported Task").unwrap();
    assert_eq!(urgent_task["priority"], 1); // 5 - 4 = 1

    let normal_task = tasks.iter().find(|t| t["title"] == "Normal Priority Task").unwrap();
    assert_eq!(normal_task["priority"], 4); // 5 - 1 = 4

    // 4. Test Idempotency: Re-importing should update, not duplicate
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "import", "todoist", &td_sample_file])
        .output()
        .expect("re-import todoist failed");
    assert!(out.status.success());

    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "--json", "task", "list"])
        .output()
        .expect("list tasks after re-import");
    assert!(out.status.success());
    let tasks_after: Vec<serde_json::Value> = serde_json::from_str(&output_str(&out)).unwrap();
    assert_eq!(tasks_after.len(), 2, "Tasks should not be duplicated on re-import");

    // 5. Export back to Todoist format
    let out = Command::new(nyd_bin())
        .args(["--db", &db_path, "export", "todoist", "-o", &td_export_file])
        .output()
        .expect("export todoist failed");
    assert!(out.status.success(), "export stderr: {}", String::from_utf8_lossy(&out.stderr));

    let exported_str = std::fs::read_to_string(&td_export_file).unwrap();
    let exported_json: serde_json::Value = serde_json::from_str(&exported_str).unwrap();
    let exported_items = exported_json
        .get("tasks")
        .or_else(|| exported_json.get("items"))
        .and_then(|v| v.as_array())
        .expect("tasks or items array");
    assert_eq!(exported_items.len(), 2);

    // Verify reverse priority conversion
    let exported_urgent = exported_items.iter().find(|i| i["content"] == "Todoist Imported Task").unwrap();
    assert_eq!(exported_urgent["priority"], 4); // NYD p1 -> Todoist p4

    // Clean up
    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(&td_sample_file);
    let _ = std::fs::remove_file(&td_export_file);
}

fn output_str(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn collect_web_bridge_routes(dir: &std::path::Path, out: &mut std::collections::BTreeSet<String>) {
    let entries = std::fs::read_dir(dir).expect("read web src dir");
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_web_bridge_routes(&path, out);
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "js" && ext != "jsx" {
            continue;
        }
        let content = std::fs::read_to_string(&path).expect("read web source file");
        let needle = "${bridgeUrl}/api/";
        let mut rest = content.as_str();
        while let Some(idx) = rest.find(needle) {
            rest = &rest[idx + needle.len()..];
            let mut raw = String::from("/api/");
            let mut chars = rest.chars().peekable();
            while let Some(c) = chars.next() {
                if c == '$' && chars.peek() == Some(&'{') {
                    chars.next();
                    let mut depth = 1;
                    for inner in chars.by_ref() {
                        if inner == '{' {
                            depth += 1;
                        } else if inner == '}' {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                    }
                    raw.push_str(":id");
                } else if matches!(c, '?' | '`' | '\'' | '"' | ')' | ' ' | '\n' | '\r') {
                    break;
                } else {
                    raw.push(c);
                }
            }
            out.insert(raw);
        }
    }
}

#[test]
fn test_webui_api_route_parity() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let web_src = manifest_dir.join("../../web/src");
    let serve_local_path = manifest_dir.join("src/serve_local.rs");

    let mut web_routes = std::collections::BTreeSet::new();
    collect_web_bridge_routes(&web_src, &mut web_routes);
    assert!(
        !web_routes.is_empty(),
        "expected to find ${{bridgeUrl}}/api/... calls in {}",
        web_src.display()
    );

    let serve_local_src =
        std::fs::read_to_string(&serve_local_path).expect("read serve_local.rs");
    for route in &web_routes {
        let route_pattern = format!("\"{route}\"");
        assert!(
            serve_local_src.contains(&route_pattern),
            "Web UI calls bridge route {route}, but {route_pattern} is missing from serve_local.rs"
        );
    }
}
