# Task Filtering & Saved Filters

NotYetDone implements rich, boolean-logic task filtering in the core library (`nyd-core::filter`), ensuring identical query parsing and evaluation across the backend server (`nyd-server` REST & GraphQL APIs) and offline-first clients (`nyd-sdk` / UniFFI). Clients never need to implement filtering logic themselves.

---

## Architecture

- **Core Engine ([`nyd-core/src/filter.rs`](../src/crates/nyd-core/src/filter.rs))**: Lexer, recursive-descent parser, human date parser, and AST evaluator (`parse_filter`, `parse_human_date`, `evaluate_filter`, `FilterContext`).
- **Backend Server (`nyd-server`)**:
  - `ServerStore::filter_tasks` evaluates filter expressions against workspace tasks, resolved project hierarchies, and workspace members.
  - `ServerStore::list_workspace_filters` computes `taskCount` (open, non-deleted matching tasks) in a single in-memory pass over workspace tasks.
- **SDK (`nyd-sdk`)**:
  - `NydClient::filter_tasks(workspace_id, filter)` and `TaskFilter.filter` are exported via UniFFI.
  - `NydClient::list_saved_filters`, `create_saved_filter`, `update_saved_filter`, and `delete_saved_filter` manage saved filters in local SQLite (`workspace_filters`).

---

## Filter Query Syntax

### 1. Boolean Operators & Grouping

| Operator | Meaning | Precedence |
| :--- | :--- | :--- |
| `!` | Logical NOT (unary negation) | Highest |
| `&` | Logical AND | Middle |
| `\|` | Logical OR | Lowest |
| `(...)` | Grouping | Overrides precedence |

Example:
```text
(@@Engineering | @Design) & (#urgent | p1) & !complete
```

### 2. Implicit Boolean Clustering

When adjacent tokens are written without explicit `&` or `|` operators within the same parenthesized group:
- **Repeated tokens of the same type** (even if non-adjacent within that group) gain an implicit `|`.
- **Clusters of different token types** gain an implicit `&`.

For example:
```text
#work @eng #urgent @ops
```
is parsed identically to:
```text
(#work | #urgent) & (@eng | @ops)
```

### 3. Field Selection & Quoting

- Syntax: `<field>:<value>` (whitespace around `:` is optional).
- Multiple values: `<field>:<val1>,<val2>` matches if **any** value matches (OR).
- Values containing whitespace or special characters are enclosed in backticks:
  ```text
  project:`Q4 Planning` & label:`high priority`,urgent
  ```

### 4. Presence & Missing Metadata

- `<field>` (without `:value`) matches tasks where that metadata is present / non-empty (e.g., `due`, `deadline`, `assignee`, `complete`).
- `!<field>` matches tasks missing that metadata (e.g., `!due`, `!project`, `!label`, `!complete`).

### 5. Shorthands

| Shorthand | Equivalent | Behavior |
| :--- | :--- | :--- |
| `@<project>` | `project:<project>` | Matches tasks directly in `<project>` (case-insensitive name or UUID). Use backticks for spaces: ``@`My Project` ``. |
| `@@<project>` | `projects:<project>` | Matches tasks in `<project>` **and all descendant sub-projects**. |
| `#<label>` | `label:<label>` | Matches tasks with `<label>` (case-insensitive, matching `TaskView.labels`). |
| `p1` – `p4` | `priority:1` – `priority:4` | Matches task priority `1` (urgent) through `4` (low). |

### 6. Date Fields & Human Dates

Date fields support `before:` and `after:` qualifiers as well as exact day matching (`<field>:<date>`):

```text
created before: -4 hours
due after: yesterday & due before: +8 days
deadline before: Jan 3
updated after: 4 hours ago
```

Supported human date values:
- Keywords: `today`, `tomorrow`, `yesterday`
- Calendar dates: `Jan 3`, `January 3`, `3 Jan`, `1/3`, `1/3/2026`, `2026-01-03`, RFC-3339
- Times of day: `3pm`, `9:30am`, `14:30`, `today at 3pm`, `Jan 3 9:30am` (evaluated in the user's configured timezone)
- Relative offsets: `+4 hours`, `-4 hours`, `in 1 min`, `in 1 minute`, `4 hours ago`, `2 days ago`, `+7 days`, `+1 week` (and compact forms like `+4h`, `-30m`, `+2d`)

### 7. Fallback Text Search

Any substring that does not match an operator, field, or shorthand—or any double-quoted string `"<query>"`—is treated as a case-insensitive text query matching default fields (`title` and `description`):

```text
buy organic milk
"quarterly budget" & !complete
```

---

## Supported Fields Reference

| Field | Aliases | Type / Notes |
| :--- | :--- | :--- |
| `title` | — | Substring match |
| `description` | `desc` | Substring match |
| `status` | — | `Todo`, `InProgress`, `Blocked`, `Done` (case-insensitive) |
| `complete` | — | Boolean (`complete` / `!complete`, or `complete:true`/`false`) |
| `priority` | `p` | `1`–`4` (or `p1`–`p4`) |
| `project` | — | Direct project name or UUID |
| `projects` | — | Project name or UUID + all descendants |
| `label` | — | Label name (case-insensitive) |
| `assignee` | `assignee_id` | Username, display name, or user UUID |
| `creator` | `creator_id` | Username, display name, or user UUID |
| `assigner` | `assigner_id` | Username, display name, or user UUID |
| `completed_by` | `completed_by_id` | Username, display name, or user UUID |
| `section` | `section_id` | Section UUID |
| `parent` | `parent_task_id` | Parent task UUID |
| `due` | — | Date / datetime (`before:`, `after:`, or day match) |
| `deadline` | — | Date (`before:`, `after:`, or day match) |
| `started` | — | Date (`before:`, `after:`, or day match) |
| `created` | — | Datetime (`before:`, `after:`, or day match) |
| `updated` | — | Datetime (`before:`, `after:`, or day match) |
| `completed` | — | Datetime (`before:`, `after:`, or day match) |
| `duration` | — | Numeric duration amount |
| `recurring` | `is_recurring` | Boolean (`true`/`false`) |
| `url` | — | Substring match |
| `deleted` | — | Boolean (`true`/`false`) |

---

## Saved Filters

Workspaces support persistent **Saved Filters** (`workspace_filters` table in PostgreSQL and SQLite), storing `id`, `workspace_id`, `name`, `query`, `color`, `created_at`, and `updated_at`. Filter syntax is validated on creation and update.

- **Web UI**: Saved filters appear in the sidebar under **Filters** (above **Projects**) with live open-task counts, right-click context menus, and a `...` menu in the filter view for editing, custom colors, and deletion.
- **Built-in Web UI Views**:
  - **Inbox**: `!project`
  - **Today**: `due before: tomorrow | started:today | deadline before: tomorrow`
  - **Upcoming**: `(due after: yesterday & due before: +7 days) | (deadline after: yesterday & deadline before: +7 days)`

---

## API & SDK Usage

### REST API
- Filter tasks: `GET /v1/workspaces/:ws_id/tasks?filter=<url-encoded-query>`
- Saved filters:
  - `GET /v1/workspaces/:ws_id/filters`
  - `POST /v1/workspaces/:ws_id/filters` (`{ name, query, color }`)
  - `PATCH /v1/workspaces/:ws_id/filters/:filter_id`
  - `DELETE /v1/workspaces/:ws_id/filters/:filter_id`

### GraphQL
```graphql
query {
  workspace(id: "...") {
    filters {
      id
      name
      query
      color
      taskCount
    }
    tasks(filter: "@@Engineering & !complete", first: 50) {
      nodes {
        id
        title
        priority
      }
    }
  }
}
```

### SDK (Rust / UniFFI)
```rust
let tasks = client.filter_tasks(workspace_id.clone(), "@@Engineering & p1,p2".into())?;
let saved = client.create_saved_filter(
    workspace_id,
    "Urgent Eng".into(),
    "@@Engineering & (#urgent | p1)".into(),
    Some("#dc2626".into()),
)?;
```
