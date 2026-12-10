use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use serde::{Deserialize, Serialize};

use crate::dto::{
    CreateProjectInput, CreateTaskInput, TaskDeadlineView, TaskDueView, TaskDurationView,
    UpdateProjectInput, UpdateTaskInput,
};
use crate::extract_primary_foreign_id;
use super::{ExportContext, ExportResult, Exporter, ImportContext, ImportResult, Importer};

fn string_or_number<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StrOrNum {
        String(String),
        I64(i64),
        U64(u64),
        F64(f64),
    }

    let sn = StrOrNum::deserialize(deserializer)?;
    Ok(match sn {
        StrOrNum::String(s) => s,
        StrOrNum::I64(n) => n.to_string(),
        StrOrNum::U64(n) => n.to_string(),
        StrOrNum::F64(n) => n.to_string(),
    })
}

fn opt_string_or_number<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StrOrNum {
        String(String),
        I64(i64),
        U64(u64),
        F64(f64),
    }

    let opt: Option<StrOrNum> = Option::deserialize(deserializer)?;
    Ok(opt.map(|sn| match sn {
        StrOrNum::String(s) => s,
        StrOrNum::I64(n) => n.to_string(),
        StrOrNum::U64(n) => n.to_string(),
        StrOrNum::F64(n) => n.to_string(),
    }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistProject {
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_favorite: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_inbox_project: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistLabel {
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistFilter {
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub query: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, alias = "order", skip_serializing_if = "Option::is_none")]
    pub item_order: Option<i32>,
    #[serde(default)]
    pub is_deleted: bool,
}

pub fn todoist_color_to_hex(color: Option<&str>) -> Option<String> {
    let raw = color?.trim();
    if raw.is_empty() {
        return None;
    }
    if raw.starts_with('#') && raw.len() == 7 && raw[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(raw.to_ascii_lowercase());
    }
    let hex = match raw.to_ascii_lowercase().as_str() {
        "berry_red" => "#b8256f",
        "red" => "#db4035",
        "orange" => "#ff9933",
        "yellow" => "#fad000",
        "olive_green" => "#afb83b",
        "lime_green" => "#7ecc49",
        "green" => "#299438",
        "mint_green" => "#6accbc",
        "teal" => "#158fad",
        "sky_blue" => "#14aaf5",
        "light_blue" => "#96c3eb",
        "blue" => "#4073ff",
        "grape" => "#884dff",
        "violet" => "#af38eb",
        "lavender" => "#eb96eb",
        "magenta" => "#e05194",
        "salmon" => "#ff8d85",
        "charcoal" => "#808080",
        "grey" => "#b8b8b8",
        "taupe" => "#ccac93",
        _ => return None,
    };
    Some(hex.to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistTask {
    #[serde(deserialize_with = "string_or_number")]
    pub id: String,
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub section_id: Option<String>,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, alias = "checked")]
    pub is_completed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<TodoistDue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<TodoistDeadline>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<TodoistDuration>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default, deserialize_with = "opt_string_or_number", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistDue {
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datetime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default)]
    pub is_recurring: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistDeadline {
    #[serde(default)]
    pub date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoistDuration {
    #[serde(default)]
    pub amount: u32,
    #[serde(default)]
    pub unit: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TodoistExport {
    #[serde(default)]
    pub projects: Vec<TodoistProject>,
    #[serde(default, alias = "items")]
    pub tasks: Vec<TodoistTask>,
}

pub struct TodoistImporter;
pub struct TodoistExporter;

#[cfg(feature = "remote-import")]
async fn fetch_todoist_paged(
    client: &reqwest::Client,
    endpoint: &str,
    token: &str,
) -> Result<Vec<serde_json::Value>, String> {
    let mut all_items = Vec::new();
    let mut cursor: Option<String> = None;

    loop {
        let mut req = client.get(endpoint).bearer_auth(token);
        if let Some(ref c) = cursor {
            req = req.query(&[("cursor", c)]);
        }

        let resp = req
            .send()
            .await
            .map_err(|e| format!("Failed to connect to Todoist API: {e}"))?;

        if !resp.status().is_success() {
            let err_body = resp.text().await.unwrap_or_default();
            return Err(format!("Todoist API error fetching {endpoint}: {err_body}"));
        }

        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse Todoist response from {endpoint}: {e}"))?;

        if let Some(results) = body.get("results").and_then(|r| r.as_array()) {
            all_items.extend(results.iter().cloned());
            if let Some(next_cursor) = body.get("next_cursor").and_then(|c| c.as_str()) {
                if !next_cursor.is_empty() {
                    cursor = Some(next_cursor.to_string());
                    continue;
                }
            }
        } else if let Some(items) = body.as_array() {
            all_items.extend(items.iter().cloned());
        } else {
            all_items.push(body);
        }
        break;
    }

    Ok(all_items)
}

#[cfg(feature = "remote-import")]
async fn fetch_todoist_filters(http: &reqwest::Client, token: &str) -> Vec<serde_json::Value> {
    if let Ok(items) = fetch_todoist_paged(http, "https://api.todoist.com/api/v1/filters", token).await {
        if !items.is_empty() {
            return items;
        }
    }
    for sync_url in [
        "https://api.todoist.com/api/v1/sync",
        "https://api.todoist.com/sync/v9/sync",
    ] {
        if let Ok(resp) = http
            .post(sync_url)
            .bearer_auth(token)
            .form(&[("sync_token", "*"), ("resource_types", r#"["filters"]"#)])
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(body) = resp.json::<serde_json::Value>().await {
                    if let Some(arr) = body.get("filters").and_then(|v| v.as_array()) {
                        return arr.clone();
                    }
                }
            }
        }
    }
    Vec::new()
}

#[cfg(feature = "remote-import")]
pub async fn fetch_todoist_api_bytes(token: &str) -> Result<Vec<u8>, String> {
    let http = reqwest::Client::new();
    let projects = fetch_todoist_paged(&http, "https://api.todoist.com/api/v1/projects", token).await?;
    let tasks = fetch_todoist_paged(&http, "https://api.todoist.com/api/v1/tasks", token).await?;
    let labels = fetch_todoist_paged(&http, "https://api.todoist.com/api/v1/labels", token)
        .await
        .unwrap_or_default();
    let filters = fetch_todoist_filters(&http, token).await;

    let combined = serde_json::json!({
        "projects": projects,
        "labels": labels,
        "filters": filters,
        "tasks": tasks,
    });

    serde_json::to_vec(&combined).map_err(|e| format!("Failed to serialize Todoist payload: {e}"))
}

#[cfg(feature = "remote-import")]
pub async fn prepare_todoist_import_payload(body: &[u8]) -> Result<Vec<u8>, String> {
    if let Ok(val) = serde_json::from_slice::<serde_json::Value>(body) {
        let token_opt = val
            .get("api_token")
            .or_else(|| val.get("token"))
            .and_then(|t| t.as_str());
        if let Some(token) = token_opt {
            return fetch_todoist_api_bytes(token).await;
        }
    }
    Ok(body.to_vec())
}

fn parse_todoist_projects(val_arr: &[serde_json::Value], errors: &mut Vec<String>) -> Vec<TodoistProject> {
    let mut projects = Vec::new();
    for v in val_arr {
        match serde_json::from_value::<TodoistProject>(v.clone()) {
            Ok(p) => projects.push(p),
            Err(e) => errors.push(format!("Failed to parse Todoist project: {e}")),
        }
    }
    projects
}

fn parse_todoist_labels(val_arr: &[serde_json::Value], errors: &mut Vec<String>) -> Vec<TodoistLabel> {
    let mut labels = Vec::new();
    for v in val_arr {
        match serde_json::from_value::<TodoistLabel>(v.clone()) {
            Ok(l) => labels.push(l),
            Err(e) => errors.push(format!("Failed to parse Todoist label: {e}")),
        }
    }
    labels
}

fn parse_todoist_filters(val_arr: &[serde_json::Value], errors: &mut Vec<String>) -> Vec<TodoistFilter> {
    let mut filters = Vec::new();
    for v in val_arr {
        match serde_json::from_value::<TodoistFilter>(v.clone()) {
            Ok(f) => filters.push(f),
            Err(e) => errors.push(format!("Failed to parse Todoist filter: {e}")),
        }
    }
    filters
}

fn parse_todoist_tasks(val_arr: &[serde_json::Value], errors: &mut Vec<String>) -> Vec<TodoistTask> {
    let mut tasks = Vec::new();
    for v in val_arr {
        match serde_json::from_value::<TodoistTask>(v.clone()) {
            Ok(t) => tasks.push(t),
            Err(e) => errors.push(format!("Failed to parse Todoist task: {e}")),
        }
    }
    tasks
}

/// Translate Todoist filter query syntax into NotYetDone (`nyd-core::filter`) syntax.
pub fn translate_todoist_filter(query: &str) -> String {
    let bytes = query.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + 16);
    let mut i = 0;
    let mut after_colon = false;
    let mut stripped_term = false;

    let is_word_char = |b: u8| -> bool {
        b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
    };

    let match_ci_phrase = |pos: usize, phrase: &str| -> Option<usize> {
        let end = pos + phrase.len();
        if end > len {
            return None;
        }
        let slice = std::str::from_utf8(&bytes[pos..end]).ok()?;
        if !slice.eq_ignore_ascii_case(phrase) {
            return None;
        }
        let prev_ok = pos == 0 || !is_word_char(bytes[pos - 1]);
        let next_ok = end == len || !is_word_char(bytes[end]);
        if prev_ok && next_ok {
            Some(end)
        } else {
            None
        }
    };

    while i < len {
        let ch = bytes[i] as char;

        // Preserve quoted strings and backtick strings verbatim
        if ch == '"' || ch == '\'' || ch == '`' {
            let quote = ch;
            out.push(quote);
            i += 1;
            while i < len {
                let c = bytes[i] as char;
                out.push(c);
                i += 1;
                if c == '\\' && i < len {
                    out.push(bytes[i] as char);
                    i += 1;
                } else if c == quote {
                    break;
                }
            }
            after_colon = false;
            continue;
        }

        // Top-level comma in Todoist separates filter views (union -> |)
        if ch == ',' {
            if after_colon {
                out.push(',');
                i += 1;
            } else {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
                out.push('|');
                out.push(' ');
                i += 1;
                while i < len && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                after_colon = false;
            }
            continue;
        }

        // Operators reset `after_colon`
        if ch == '&' || ch == '|' || ch == '(' || ch == ')' || ch == '!' {
            out.push(ch);
            i += 1;
            after_colon = false;
            continue;
        }

        if ch == ':' {
            out.push(':');
            i += 1;
            after_colon = true;
            continue;
        }

        // Handle Todoist `#Project` -> `@Project`, `##Project` -> `@@Project`, `@label` -> `#label`
        // (auto-backtick if name contains spaces)
        if (ch == '#' || ch == '@') && !after_colon {
            let is_hash = ch == '#';
            let is_double_hash = is_hash && i + 1 < len && bytes[i + 1] as char == '#';
            if is_double_hash {
                out.push_str("@@");
                i += 2;
            } else if is_hash {
                out.push('@');
                i += 1;
            } else {
                out.push('#');
                i += 1;
            }
            // If already quoted or backticked, let the next iteration handle it
            if i < len && matches!(bytes[i] as char, '"' | '\'' | '`') {
                continue;
            }
            let start = i;
            while i < len {
                let c = bytes[i] as char;
                if matches!(c, '&' | '|' | ',' | '(' | ')' | '!' | '#' | '@') {
                    break;
                }
                i += 1;
            }
            let raw_name = std::str::from_utf8(&bytes[start..i]).unwrap_or("");
            let trimmed = raw_name.trim_end();
            let trailing_ws_len = raw_name.len() - trimmed.len();
            if is_hash && trimmed.eq_ignore_ascii_case("inbox") {
                let prefix_len = if is_double_hash { 2 } else { 1 };
                out.truncate(out.len() - prefix_len);
                out.push_str("!project");
            } else if trimmed.contains(char::is_whitespace) || trimmed.contains(':') {
                out.push('`');
                out.push_str(trimmed);
                out.push('`');
            } else {
                out.push_str(trimmed);
            }
            if trailing_ws_len > 0 {
                out.push_str(&raw_name[trimmed.len()..]);
            }
            continue;
        }

        if ch.is_ascii_whitespace() {
            out.push(ch);
            i += 1;
            continue;
        }

        if !after_colon {
            // Check `field:` aliases first
            if let Some(end) = match_ci_phrase(i, "due before")
                .or_else(|| match_ci_phrase(i, "date before"))
            {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("due before:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "due after")
                .or_else(|| match_ci_phrase(i, "date after"))
            {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("due after:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "added before") {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("created before:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "added after") {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("created after:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "due on")
                .or_else(|| match_ci_phrase(i, "due_date"))
                .or_else(|| match_ci_phrase(i, "date"))
            {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("due:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "added on")
                .or_else(|| match_ci_phrase(i, "added"))
            {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("created:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "labels") {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("label:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "assigned to") {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("assignee:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "assigned by") {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("assigner:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "created by")
                .or_else(|| match_ci_phrase(i, "added by"))
            {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    out.push_str("creator:");
                    i = k + 1;
                    after_colon = true;
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "search") {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    i = k + 1;
                    while i < len && bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    continue;
                }
            }
            if let Some(end) = match_ci_phrase(i, "workspace") {
                let mut k = end;
                while k < len && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < len && bytes[k] == b':' {
                    i = k + 1;
                    while i < len && bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if i < len && matches!(bytes[i] as char, '"' | '\'' | '`') {
                        let quote = bytes[i];
                        i += 1;
                        while i < len {
                            let b = bytes[i];
                            i += 1;
                            if b == b'\\' && i < len {
                                i += 1;
                            } else if b == quote {
                                break;
                            }
                        }
                    } else {
                        while i < len {
                            let c = bytes[i] as char;
                            if matches!(c, '&' | '|' | ',' | '(' | ')' | '!') {
                                break;
                            }
                            i += 1;
                        }
                    }
                    let trimmed_len = out.trim_end().len();
                    if out[..trimmed_len].ends_with('!') {
                        out.truncate(trimmed_len - 1);
                    }
                    stripped_term = true;
                    continue;
                }
            }

            // Multi-word Todoist keywords
            if let Some(end) = match_ci_phrase(i, "no due date")
                .or_else(|| match_ci_phrase(i, "no date"))
            {
                out.push_str("!due");
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "no deadline") {
                out.push_str("!deadline");
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "no labels") {
                out.push_str("!label");
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "no assignee") {
                out.push_str("!assignee");
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "shared") {
                let trimmed_len = out.trim_end().len();
                if out[..trimmed_len].ends_with('!') {
                    out.truncate(trimmed_len - 1);
                }
                stripped_term = true;
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "no priority") {
                out.push_str("p4");
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "next 7 days")
                .or_else(|| match_ci_phrase(i, "7 days"))
            {
                out.push_str("(due: today | (due after: today & due before: +7 days))");
                i = end;
                continue;
            }

            // Single-word Todoist date/entity shorthands (only when not followed by `:`)
            if let Some(end) = match_ci_phrase(i, "overdue")
                .or_else(|| match_ci_phrase(i, "od"))
            {
                out.push_str("overdue");
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "today") {
                out.push_str("due: today");
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "tomorrow") {
                out.push_str("due: tomorrow");
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "yesterday") {
                out.push_str("due: yesterday");
                i = end;
                continue;
            }
            if let Some(end) = match_ci_phrase(i, "subtask") {
                out.push_str("parent");
                i = end;
                continue;
            }
        }

        // Advance one UTF-8 character
        let rest = std::str::from_utf8(&bytes[i..]).unwrap_or("");
        if let Some(c) = rest.chars().next() {
            out.push(c);
            i += c.len_utf8();
        } else {
            i += 1;
        }
    }

    if stripped_term {
        cleanup_stripped_filter(&out)
    } else {
        out.trim().to_string()
    }
}

/// Remove dangling binary operators or empty `()` left behind when stripping Todoist-only terms like `workspace: ...`.
fn cleanup_stripped_filter(input: &str) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut stack: Vec<(usize, bool, Option<char>)> = vec![(0, false, None)];
    let mut i = 0;

    while i < len {
        let ch = bytes[i] as char;
        if ch == '"' || ch == '\'' || ch == '`' {
            let (_, has_op, pending) = stack.last_mut().unwrap();
            if *has_op {
                if let Some(op) = pending.take() {
                    if !out.ends_with(' ') && !out.is_empty() {
                        out.push(' ');
                    }
                    out.push(op);
                    out.push(' ');
                }
            } else {
                *pending = None;
            }
            *has_op = true;

            let quote = ch;
            out.push(quote);
            i += 1;
            while i < len {
                let c = bytes[i] as char;
                out.push(c);
                i += 1;
                if c == '\\' && i < len {
                    out.push(bytes[i] as char);
                    i += 1;
                } else if c == quote {
                    break;
                }
            }
            continue;
        }

        if ch.is_ascii_whitespace() {
            let (_, has_op, pending) = stack.last().unwrap();
            if *has_op
                && pending.is_none()
                && !out.is_empty()
                && !out.ends_with(' ')
                && !out.ends_with('(')
            {
                out.push(' ');
            }
            i += 1;
            continue;
        }

        if ch == '&' || ch == '|' {
            let (_, has_op, pending) = stack.last_mut().unwrap();
            if *has_op {
                *pending = Some(ch);
            }
            i += 1;
            continue;
        }

        if ch == '(' {
            let (_, has_op, pending) = stack.last_mut().unwrap();
            if *has_op {
                if let Some(op) = pending.take() {
                    if !out.ends_with(' ') && !out.is_empty() {
                        out.push(' ');
                    }
                    out.push(op);
                    out.push(' ');
                }
            } else {
                *pending = None;
            }
            let start_idx = out.len();
            out.push('(');
            stack.push((start_idx, false, None));
            i += 1;
            continue;
        }

        if ch == ')' {
            if stack.len() > 1 {
                let (start_idx, has_op, _) = stack.pop().unwrap();
                if !has_op {
                    out.truncate(start_idx);
                } else {
                    while out.ends_with(' ') {
                        out.pop();
                    }
                    out.push(')');
                    stack.last_mut().unwrap().1 = true;
                }
            }
            i += 1;
            continue;
        }

        let (_, has_op, pending) = stack.last_mut().unwrap();
        if *has_op {
            if let Some(op) = pending.take() {
                if !out.ends_with(' ') && !out.is_empty() {
                    out.push(' ');
                }
                out.push(op);
                out.push(' ');
            }
        } else {
            *pending = None;
        }
        *has_op = true;

        let rest = std::str::from_utf8(&bytes[i..]).unwrap_or("");
        if let Some(c) = rest.chars().next() {
            out.push(c);
            i += c.len_utf8();
        } else {
            i += 1;
        }
    }

    out.trim().to_string()
}

impl Importer for TodoistImporter {
    fn name(&self) -> &'static str {
        "todoist"
    }

    fn description(&self) -> &'static str {
        "Todoist JSON export and REST/Sync format"
    }

    fn import(
        &self,
        reader: &mut dyn Read,
        ctx: &ImportContext,
    ) -> Result<ImportResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut raw = String::new();
        reader.read_to_string(&mut raw)?;

        let mut tasks_created = 0;
        let mut tasks_updated = 0;
        let mut projects_created = 0;
        let mut projects_updated = 0;
        let mut errors = Vec::new();
        let ws_id = ctx.workspace_id.to_string();

        let mut project_mapping: HashMap<String, String> = HashMap::new();
        let mut task_mapping: HashMap<String, String> = HashMap::new();
        let mut project_colors: HashMap<String, String> = HashMap::new();

        let root: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|e| format!("Input is not valid JSON: {e}"))?;

        let mut projects = Vec::new();
        let mut tasks = Vec::new();
        let mut labels = Vec::new();
        let mut filters = Vec::new();

        if let Some(p_val) = root.get("projects") {
            if let Some(arr) = p_val.as_array() {
                projects.extend(parse_todoist_projects(arr, &mut errors));
            } else if let Some(arr) = p_val.get("results").and_then(|r| r.as_array()) {
                projects.extend(parse_todoist_projects(arr, &mut errors));
            }
        }

        if let Some(l_val) = root.get("labels") {
            if let Some(arr) = l_val.as_array() {
                labels.extend(parse_todoist_labels(arr, &mut errors));
            } else if let Some(arr) = l_val.get("results").and_then(|r| r.as_array()) {
                labels.extend(parse_todoist_labels(arr, &mut errors));
            }
        }

        if let Some(f_val) = root.get("filters") {
            if let Some(arr) = f_val.as_array() {
                filters.extend(parse_todoist_filters(arr, &mut errors));
            } else if let Some(arr) = f_val.get("results").and_then(|r| r.as_array()) {
                filters.extend(parse_todoist_filters(arr, &mut errors));
            }
        }

        let t_val = root.get("tasks").or_else(|| root.get("items"));
        if let Some(t_val) = t_val {
            if let Some(arr) = t_val.as_array() {
                tasks.extend(parse_todoist_tasks(arr, &mut errors));
            } else if let Some(arr) = t_val.get("results").and_then(|r| r.as_array()) {
                tasks.extend(parse_todoist_tasks(arr, &mut errors));
            }
        }

        // If top-level is an array or has a single "results" array
        let top_array = root.as_array().or_else(|| root.get("results").and_then(|r| r.as_array()));
        if let Some(arr) = top_array {
            for v in arr {
                if v.get("content").is_some() {
                    match serde_json::from_value::<TodoistTask>(v.clone()) {
                        Ok(t) => tasks.push(t),
                        Err(e) => errors.push(format!("Failed to parse Todoist task: {e}")),
                    }
                } else if v.get("name").is_some() {
                    match serde_json::from_value::<TodoistProject>(v.clone()) {
                        Ok(p) => projects.push(p),
                        Err(e) => errors.push(format!("Failed to parse Todoist project: {e}")),
                    }
                }
            }
        }

        let has_todoist_structure = (root.is_object()
            && (root.get("projects").is_some()
                || root.get("labels").is_some()
                || root.get("filters").is_some()
                || root.get("tasks").is_some()
                || root.get("items").is_some()
                || root.get("results").is_some()))
            || root.is_array();

        if projects.is_empty() && labels.is_empty() && filters.is_empty() && tasks.is_empty() && !has_todoist_structure {
            return Err("Input is not valid Todoist JSON data".into());
        }

        ctx.store.begin_batch()?;

        // 0. Import Labels & their Todoist colors
        for label in labels {
            let clean = label.name.trim();
            if clean.is_empty() {
                continue;
            }
            let hex = todoist_color_to_hex(label.color.as_deref());
            if let Err(e) = ctx.store.upsert_label(&ws_id, clean, hex.as_deref()) {
                errors.push(format!("Failed to upsert label {}: {e}", clean));
            }
        }

        // 0b. Import Saved Filters & their Todoist colors (preserving Todoist item_order)
        filters.sort_by_key(|f| f.item_order.unwrap_or(i32::MAX));
        for filter in filters {
            if filter.is_deleted {
                continue;
            }
            let clean_name = filter.name.trim();
            let translated_query = translate_todoist_filter(filter.query.trim());
            if clean_name.is_empty() || translated_query.is_empty() {
                continue;
            }
            let hex = todoist_color_to_hex(filter.color.as_deref());
            if let Err(e) = ctx
                .store
                .upsert_saved_filter(&ws_id, clean_name, &translated_query, hex.as_deref())
            {
                errors.push(format!(
                    "Failed to import filter {clean_name} (query `{translated_query}`): {e}"
                ));
            }
        }

        let mut inbox_project_ids: std::collections::HashSet<String> = std::collections::HashSet::new();

        // 1. Import Projects
        for proj in projects {
            let is_inbox = proj.is_inbox_project == Some(true)
                || (proj.is_inbox_project.is_none()
                    && proj.parent_id.is_none()
                    && proj.name.eq_ignore_ascii_case("Inbox"));
            if is_inbox {
                inbox_project_ids.insert(proj.id);
                continue;
            }

            let existing_id = ctx.store.find_by_foreign_id(&ws_id, "project", "todoist", &proj.id)?;

            let parent_id = proj.parent_id
                .as_ref()
                .and_then(|p| {
                    project_mapping.get(p).cloned().or_else(|| {
                        ctx.store.find_by_foreign_id(&ws_id, "project", "todoist", p).ok().flatten()
                    })
                });

            let proj_hex = todoist_color_to_hex(proj.color.as_deref());

            if let Some(nyd_id) = existing_id {
                let update = UpdateProjectInput {
                    workspace_id: ws_id.clone(),
                    project_id: nyd_id.clone(),
                    name: Some(proj.name),
                    description: None,
                    parent_project_id: parent_id,
                    clear_parent_project: false,
                    status: None,
                    priority: None,
                    sort_key: None,
                    foreign_sync_ids: None,
                    set_foreign_sync_id: Some(("todoist".into(), serde_json::json!(proj.id))),
                    remove_foreign_sync_id: None,
                    created_at: None,
                    updated_at: None,
                };
                if ctx.store.update_project(update).is_ok() {
                    projects_updated += 1;
                    if let Some(hex) = proj_hex {
                        project_colors.insert(nyd_id.clone(), hex);
                    }
                    project_mapping.insert(proj.id, nyd_id);
                }
            } else {
                let mut foreign_sync_ids = BTreeMap::new();
                foreign_sync_ids.insert("todoist".into(), serde_json::json!(proj.id));
                let input = CreateProjectInput {
                    workspace_id: ws_id.clone(),
                    name: proj.name,
                    description: String::new(),
                    parent_project_id: parent_id,
                    foreign_sync_ids,
                    created_at: None,
                    updated_at: None,
                };
                match ctx.store.create_project(input) {
                    Ok(created) => {
                        projects_created += 1;
                        if let Some(hex) = proj_hex {
                            project_colors.insert(created.id.clone(), hex);
                        }
                        project_mapping.insert(proj.id, created.id);
                    }
                    Err(e) => errors.push(format!("Failed to create project {}: {e}", proj.id)),
                }
            }
        }

        // 2. Import Tasks
        for task in tasks {
            let is_inbox_task = task
                .project_id
                .as_deref()
                .map(|p| inbox_project_ids.contains(p))
                .unwrap_or(false);

            let mapped_project = if is_inbox_task {
                None
            } else {
                task.project_id
                    .as_ref()
                    .and_then(|p| {
                        project_mapping.get(p).cloned().or_else(|| {
                            ctx.store.find_by_foreign_id(&ws_id, "project", "todoist", p).ok().flatten()
                        })
                    })
                    .or_else(|| ctx.default_project_id.clone())
            };

            let parent_task_id = task.parent_id
                .as_ref()
                .and_then(|p| {
                    task_mapping.get(p).cloned().or_else(|| {
                        ctx.store.find_by_foreign_id(&ws_id, "task", "todoist", p).ok().flatten()
                    })
                });

            // Convert Todoist priority (4=Urgent..1=Normal) to NotYetDone priority (1=Urgent..4=Low)
            let nyd_priority = task.priority.map(|p| (5 - p).clamp(1, 4));

            let recurrence_rule = task.due.as_ref().and_then(|d| {
                if d.is_recurring {
                    d.string.as_deref().and_then(crate::RecurrenceRule::parse)
                } else {
                    None
                }
            });

            let due_view = task.due.as_ref().and_then(|d| {
                let d_str = d.date.clone()
                    .or_else(|| d.datetime.as_ref().map(|dt| if dt.len() >= 10 { dt[..10].to_string() } else { dt.clone() }));
                d_str.map(|dt| {
                    let has_time = d.datetime.is_some() || dt.contains('T');
                    let has_explicit_offset = d
                        .datetime
                        .as_deref()
                        .or(Some(dt.as_str()))
                        .is_some_and(|s| chrono::DateTime::parse_from_rfc3339(s).is_ok());
                    let timezone = d.timezone.clone().or_else(|| {
                        if has_time && !has_explicit_offset {
                            Some("local".to_string())
                        } else {
                            None
                        }
                    });
                    TaskDueView {
                        date: dt,
                        datetime: d.datetime.clone(),
                        timezone,
                    }
                })
            });

            let deadline_view = task.deadline.as_ref().and_then(|dl| {
                dl.date.as_ref().map(|dt| TaskDeadlineView {
                    date: dt.clone(),
                    lang: None,
                })
            });

            let duration_view = task.duration.map(|dur| TaskDurationView {
                amount: dur.amount,
                unit: dur.unit,
            });

            let existing_id = ctx.store.find_by_foreign_id(&ws_id, "task", "todoist", &task.id)?;

            if let Some(nyd_id) = existing_id {
                let update = UpdateTaskInput {
                    workspace_id: ws_id.clone(),
                    task_id: nyd_id.clone(),
                    title: Some(task.content),
                    description: Some(task.description),
                    project_id: mapped_project,
                    clear_project: is_inbox_task,
                    section_id: None,
                    clear_section: false,
                    status: if task.is_completed { Some("done".into()) } else { Some("todo".into()) },
                    is_completed: Some(task.is_completed),
                    priority: nyd_priority,
                    day_order: None,
                    is_collapsed: None,
                    assignee_id: None,
                    assigner_id: None,
                    sort_key: None,
                    due_date: due_view.as_ref().map(|d| d.date.clone()),
                    due: due_view,
                    recurrence: recurrence_rule.clone(),
                    clear_recurrence: recurrence_rule.is_none(),
                    deadline: deadline_view,
                    duration: duration_view,
                    foreign_sync_ids: None,
                    set_foreign_sync_id: Some(("todoist".into(), serde_json::json!(task.id))),
                    remove_foreign_sync_id: None,
                    url: task.url,
                    created_at: task.created_at,
                    updated_at: None,
                    add_tags: Vec::new(),
                    remove_tags: Vec::new(),
                    add_labels: task.labels,
                    remove_labels: Vec::new(),
                    add_assignees: Vec::new(),
                    remove_assignees: Vec::new(),
                };

                match ctx.store.update_task(update) {
                    Ok(updated) => {
                        tasks_updated += 1;
                        task_mapping.insert(task.id, updated.id);
                    }
                    Err(e) => errors.push(format!("Failed to update task {}: {e}", task.id)),
                }
            } else {
                let mut foreign_sync_ids = BTreeMap::new();
                foreign_sync_ids.insert("todoist".into(), serde_json::json!(task.id));
                let input = CreateTaskInput {
                    workspace_id: ws_id.clone(),
                    project_id: mapped_project,
                    section_id: None,
                    parent_task_id,
                    title: task.content,
                    description: task.description,
                    priority: nyd_priority,
                    due_date: due_view.as_ref().map(|d| d.date.clone()),
                    due: due_view,
                    recurrence: recurrence_rule,
                    deadline: deadline_view,
                    duration: duration_view,
                    labels: task.labels,
                    assignee_id: None,
                    foreign_sync_ids,
                    url: task.url,
                    created_at: task.created_at,
                    updated_at: None,
                };

                match ctx.store.create_task(input) {
                    Ok(created) => {
                        tasks_created += 1;
                        task_mapping.insert(task.id, created.id.clone());
                        if task.is_completed {
                            let _ = ctx.store.update_task(UpdateTaskInput {
                                workspace_id: ws_id.clone(),
                                task_id: created.id,
                                status: Some("done".into()),
                                is_completed: Some(true),
                                ..Default::default()
                            });
                        }
                    }
                    Err(e) => errors.push(format!("Failed to create task {}: {e}", task.id)),
                }
            }
        }

        ctx.store.commit_batch()?;

        Ok(ImportResult {
            format: "todoist".to_string(),
            tasks_created,
            tasks_updated,
            projects_created,
            projects_updated,
            errors,
            project_colors,
        })
    }
}

impl Exporter for TodoistExporter {
    fn name(&self) -> &'static str {
        "todoist"
    }

    fn description(&self) -> &'static str {
        "Todoist JSON export format"
    }

    fn export(
        &self,
        writer: &mut dyn Write,
        ctx: &ExportContext,
    ) -> Result<ExportResult, Box<dyn std::error::Error + Send + Sync>> {
        let ws_id = ctx.workspace_id.to_string();

        let mut projects = ctx.store.list_projects(&ws_id)?;
        if let Some(ref pid) = ctx.project_id {
            projects.retain(|p| &p.id == pid);
        }

        let mut tasks = ctx.store.query_tasks(&ws_id, ctx.project_id.as_deref(), ctx.include_completed)?;
        if !ctx.include_completed {
            tasks.retain(|t| !t.is_completed && !t.deleted);
        }

        let td_projects: Vec<TodoistProject> = projects
            .iter()
            .map(|p| {
                let ext_id = p
                    .foreign_sync_ids
                    .get("todoist")
                    .and_then(extract_primary_foreign_id)
                    .unwrap_or_else(|| p.id.clone());
                let parent_id = p.effective_parent_id.as_ref().map(|eff| {
                    projects
                        .iter()
                        .find(|pr| &pr.id == eff)
                        .and_then(|pr| pr.foreign_sync_ids.get("todoist").and_then(extract_primary_foreign_id))
                        .unwrap_or_else(|| eff.clone())
                });
                TodoistProject {
                    id: ext_id,
                    name: p.name.clone(),
                    parent_id,
                    order: None,
                    color: None,
                    is_favorite: Some(false),
                    is_inbox_project: Some(false),
                }
            })
            .collect();

        let td_tasks: Vec<TodoistTask> = tasks
            .iter()
            .map(|t| {
                let ext_id = t
                    .foreign_sync_ids
                    .get("todoist")
                    .and_then(extract_primary_foreign_id)
                    .unwrap_or_else(|| t.id.clone());

                let mapped_proj = t.project_id.as_ref().map(|pid| {
                    projects
                        .iter()
                        .find(|pr| &pr.id == pid)
                        .and_then(|pr| pr.foreign_sync_ids.get("todoist").and_then(extract_primary_foreign_id))
                        .unwrap_or_else(|| pid.clone())
                });

                let mapped_parent = t.parent_task_id.as_ref().map(|parent_id| {
                    tasks
                        .iter()
                        .find(|tk| &tk.id == parent_id)
                        .and_then(|tk| tk.foreign_sync_ids.get("todoist").and_then(extract_primary_foreign_id))
                        .unwrap_or_else(|| parent_id.clone())
                });

                let td_priority = t.priority.map(|p| (5 - p).clamp(1, 4)).unwrap_or(1);

                let due = t.due.as_ref().map(|d| TodoistDue {
                    date: Some(d.date.clone()),
                    datetime: d.datetime.clone(),
                    string: t.recurrence.as_ref().map(|r| r.to_display_string()),
                    timezone: d.timezone.clone(),
                    is_recurring: t.recurrence.is_some(),
                });

                let deadline = t.deadline.as_ref().map(|dl| TodoistDeadline {
                    date: Some(dl.date.clone()),
                });

                let duration = t.duration.as_ref().map(|dur| TodoistDuration {
                    amount: dur.amount,
                    unit: dur.unit.clone(),
                });

                TodoistTask {
                    id: ext_id,
                    project_id: mapped_proj,
                    section_id: None,
                    content: t.title.clone(),
                    description: t.description.clone(),
                    is_completed: t.is_completed,
                    priority: Some(td_priority),
                    due,
                    deadline,
                    duration,
                    labels: t.labels.clone(),
                    parent_id: mapped_parent,
                    url: t.url.clone(),
                    created_at: Some(t.created_at.clone()),
                }
            })
            .collect();

        let export_data = TodoistExport {
            projects: td_projects,
            tasks: td_tasks,
        };

        let json_str = serde_json::to_string_pretty(&export_data)?;
        writer.write_all(json_str.as_bytes())?;
        writer.write_all(b"\n")?;

        Ok(ExportResult {
            format: "todoist".to_string(),
            tasks_exported: export_data.tasks.len(),
            projects_exported: export_data.projects.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize_numeric_and_string_ids() {
        let task_json = r#"{
            "id": 123456789,
            "content": "Test Task",
            "project_id": 987654321,
            "parent_id": null,
            "priority": 4
        }"#;
        let task: TodoistTask = serde_json::from_str(task_json).expect("deserialize numeric task id");
        assert_eq!(task.id, "123456789");
        assert_eq!(task.project_id.as_deref(), Some("987654321"));
        assert_eq!(task.priority, Some(4));

        let proj_json = r#"{
            "id": 555666,
            "name": "Projects with Numeric ID"
        }"#;
        let proj: TodoistProject = serde_json::from_str(proj_json).expect("deserialize numeric proj id");
        assert_eq!(proj.id, "555666");
        assert_eq!(proj.name, "Projects with Numeric ID");
    }

    #[test]
    fn test_deserialize_due_with_string_or_datetime() {
        let task_json = r#"{
            "id": "t1",
            "content": "Due test",
            "due": {
                "date": "2026-11-16",
                "datetime": "2026-11-16T12:00:00Z",
                "string": "today at 12pm",
                "is_recurring": false
            }
        }"#;
        let task: TodoistTask = serde_json::from_str(task_json).expect("deserialize task with due");
        assert_eq!(task.due.as_ref().and_then(|d| d.date.as_deref()), Some("2026-11-16"));

        let floating_json = r#"{
            "id": "999",
            "content": "Data Requirements for Inference Doc Writing",
            "due": {
                "date": "2026-10-26T09:00:00",
                "datetime": "2026-10-26T09:00:00",
                "timezone": null,
                "is_recurring": false
            }
        }"#;
        let floating_task: TodoistTask = serde_json::from_str(floating_json).expect("deserialize floating due");
        let d = floating_task.due.as_ref().unwrap();
        let has_time = d.datetime.is_some() || d.date.as_deref().is_some_and(|s| s.contains('T'));
        let has_explicit_offset = d
            .datetime
            .as_deref()
            .or(d.date.as_deref())
            .is_some_and(|s| chrono::DateTime::parse_from_rfc3339(s).is_ok());
        assert!(has_time && !has_explicit_offset && d.timezone.is_none());
    }

    #[test]
    fn test_translate_todoist_filters_and_colors() {
        assert_eq!(todoist_color_to_hex(Some("berry_red")), Some("#b8256f".to_string()));
        assert_eq!(todoist_color_to_hex(Some("teal")), Some("#158fad".to_string()));
        assert_eq!(todoist_color_to_hex(Some("#FF5500")), Some("#ff5500".to_string()));

        let cases = [
            ("overdue, today", "overdue | due: today"),
            ("od & #Inbox", "overdue & !project"),
            ("##Inbox & no priority", "!project & p4"),
            ("shared & today", "due: today"),
            ("today & p1 & @urgent", "due: today & p1 & #urgent"),
            ("no date & !subtask", "!due & !parent"),
            ("#My Project & due before: +7 days", "@`My Project` & due before: +7 days"),
            ("##Engineering & @urgent", "@@Engineering & #urgent"),
            ("7 days & no labels", "(due: today | (due after: today & due before: +7 days)) & !label"),
            ("assigned to: alice & due on: tomorrow", "assignee: alice & due: tomorrow"),
            (
                "(no date | deadline after: +8 days | (recurring & !due: today & !due before: today)) & !subtask & !/Someday & workspace: My Projects & !(@started | @blocked)",
                "(!due | deadline after: +8 days | (recurring & !due: today & !due before: today)) & !parent & !/Someday & !(#started | #blocked)",
            ),
            ("workspace: My Projects & today", "due: today"),
            ("today & !workspace: Team", "due: today"),
        ];

        for (input, expected) in cases {
            let translated = translate_todoist_filter(input);
            assert_eq!(translated, expected, "input: {input}");
            crate::filter::parse_filter(&translated)
                .unwrap_or_else(|e| panic!("translated filter '{translated}' failed to parse: {e}"));
        }
    }
}
