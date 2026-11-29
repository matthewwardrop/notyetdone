# 4. Client SDK, CLI & External Integrations

## 4.1 `nyd-sdk` Architecture

`nyd-sdk` provides a unified, offline-first client engine written in Rust and exported via **Mozilla `uniffi`** to Python, C, Swift, and Kotlin, as well as a native Rust API for CLI, TUI, and desktop applications.

```
+-------------------------------------------------------------------+
|                  Host Application (Rust, Python, C)               |
+-------------------------------------------------------------------+
                                  |
                        UniFFI / Native API
                                  v
+-------------------------------------------------------------------+
|                     NydClient (TaskDbClient)                      |
|  - create_project / update_project / move_project / delete_project|
|  - create_task / update_task / splice_task_description / move_task|
|  - list_projects / list_tasks / search_tasks / project_tree       |
|  - generate_sync_bundle / apply_sync_bundle                       |
+-------------------------------------------------------------------+
                 |                                 |
      Automerge CRDT Mutation           Synchronous Projection
                 v                                 v
+-------------------------------------------------------------------+
|               Single-File SQLite Store (WAL Mode)                 |
|  [ local_documents ]  <--->  [ project_index | task_index | fts5 ]|
+-------------------------------------------------------------------+
```

### Synchronous Local Read-Your-Writes
Every local mutation method on `NydClient`:
1. Loads the existing `automerge::AutoCommit` document from `local_documents` (or initializes a new one).
2. Applies the typed domain operation (e.g., `update_text` diff-to-splice on `description`, fractional index calculation for `sort_key`, OR-Set map mutation for `tags`).
3. Saves the updated Automerge binary with `dirty = 1`.
4. Immediately projects the converged document state into `task_index` / `project_index` / `task_fts` inside the **same SQLite transaction**.
5. Commits and returns the projected view model to the caller.

---

## 4.2 UniFFI Multi-Language Interface

Using `#[derive(uniffi::Record, uniffi::Enum, uniffi::Object)]` and `#[uniffi::export]`, `nyd-sdk` exposes FFI-safe types without leaking raw pointers or Automerge internals across language boundaries:

- **`NydClient::open(db_path: String, actor_user_id: String)`** (or `TaskDbClient`)
- **`NydClient::open_in_memory(actor_user_id: String)`**
- **Project Operations**:
  - `create_project(input: CreateProjectInput) -> Result<ProjectView, SdkError>`
  - `update_project(input: UpdateProjectInput) -> Result<ProjectView, SdkError>`
  - `delete_project(workspace_id: String, project_id: String) -> Result<ProjectView, SdkError>`
  - `restore_project(workspace_id: String, project_id: String) -> Result<ProjectView, SdkError>`
  - `list_projects(workspace_id: String, include_deleted: bool) -> Result<Vec<ProjectView>, SdkError>`
- **Task Operations**:
  - `create_task(input: CreateTaskInput) -> Result<TaskView, SdkError>`
  - `update_task(input: UpdateTaskInput) -> Result<TaskView, SdkError>`
  - `splice_task_description(workspace_id: String, task_id: String, start_char: u32, delete_chars: u32, insert_text: String) -> Result<TaskView, SdkError>`
  - `reorder_task(workspace_id: String, task_id: String, after_task_id: Option<String>, before_task_id: Option<String>) -> Result<TaskView, SdkError>`
  - `delete_task(workspace_id: String, task_id: String) -> Result<TaskView, SdkError>`
  - `restore_task(workspace_id: String, task_id: String) -> Result<TaskView, SdkError>`
  - `query_tasks(filter: TaskFilter) -> Result<Vec<TaskView>, SdkError>`
  - `search_tasks(workspace_id: String, query: String) -> Result<Vec<TaskView>, SdkError>`

---

## 4.3 External Integrations: REST + GraphQL over `CommandService`

External systems (webhooks, CI bots, third-party automation, web dashboards) do not maintain local Automerge replicas. Instead, they interact with `nyd-server` via **REST** or **GraphQL**:

### Unified Command Service
Both REST handlers (`axum`) and GraphQL resolvers (`async-graphql`) delegate all writes to `CommandService`:
- `CommandService` loads the authoritative Automerge document on the server, applies the domain mutation (using diff-to-splice for `description` updates), commits the change to the document store, updates the SQL projection, and broadcasts change notifications to connected WebSocket sync peers.

### REST Endpoints
- `POST /v1/users` (or `POST /v1/auth/register`) — Register a new user, automatically provision their personal default workspace (`Owner`), and issue an initial `tdb_...` bearer API token.
- `GET /v1/users` — List registered users.
- `GET /v1/me` — Return the authenticated user's profile and accessible workspaces.
- `GET /v1/me/tokens` & `POST /v1/me/tokens` — List or generate personal `tdb_...` API tokens.
- `GET /v1/workspaces` & `POST /v1/workspaces` — List or create workspaces.
- `POST /v1/workspaces/{ws_id}/members` — Grant/update member role (`Owner`, `Admin`, `Editor`, `Viewer`).
- `GET /v1/workspaces/{ws_id}/projects` — List projected projects with cycle-resolved `effective_parent_id`.
- `POST /v1/workspaces/{ws_id}/projects` — Create project via Automerge command.
- `PATCH /v1/workspaces/{ws_id}/projects/{project_id}` — Update/move project via Automerge command.
- `GET /v1/workspaces/{ws_id}/tasks` — Query tasks by project (including recursive project descendants), tag, assignee, status, priority, or full-text search.
- `POST /v1/workspaces/{ws_id}/tasks` — Create task via Automerge command.
- `PATCH /v1/workspaces/{ws_id}/tasks/{task_id}` — Update task (including diff-to-splice Markdown description edits) via Automerge command.
- `GET /v1/ws/sync` — Multiplexed two-tier Automerge WebSocket sync endpoint (supports `Authorization: Bearer tdb_...` or `?token=tdb_...`).

### GraphQL Endpoint (`POST /v1/graphql`, optional GraphiQL on `GET /`, `GET /graphiql`, `GET /v1/graphql` via `--enable-graphiql` or `NYD_ENABLE_GRAPHIQL=1`)
All entity references resolve as nested graph nodes backed by per-request `async_graphql::dataloader::DataLoader` (`HashMapCache`) instances so each entity is fetched at most once per query:
- **Queries**:
  - `me { id username displayName defaultWorkspace { id name } workspaces(first, after, offset) { totalCount pageInfo { ... } nodes { ... } } apiTokens { ... } }`
  - `user(id: String!) { id username displayName defaultWorkspace { id name } workspaces(first, after, offset) { ... } }`
  - `users { id username ... }`
  - `workspace(id: String!) { id name role members { role user { ... } workspace { ... } } task(id: String!) { ... } tasks(first, after, offset) { totalCount pageInfo { ... } edges { cursor node { ... } } nodes { ... } } project(id: String!) { ... } projects(first, after, offset) { ... } }`
  - `workspaces(first, after, offset) { totalCount pageInfo { ... } edges { cursor node { ... } } nodes { ... } }`
- **Mutations**:
  - `registerUser(input: ...)`
  - `me { createApiToken(name: String!) { apiToken tokenPrefix name createdAt } }`
  - `createWorkspace(name: String!) { id name }`
  - `workspace(id: String!) { createTask(input: ...) updateTask(id: String!, input: ...) createProject(name: String!, description: String, parentId: String) updateProject(id: String!, input: ...) addUser(userId: String!, role: WorkspaceRole!) updateUser(userId: String!, role: WorkspaceRole!) removeUser(userId: String!) }`

---

## 4.4 Command-Line Interface (`nyd-cli`) & Plugin Registry

`nyd` is the official CLI client:

- **Entity Management**: Commands for `task` (create, list, get, update, complete, uncomplete, delete, restore), `project` (create, list, update, delete), and `workspace`.
- **Machine Readability**: The `--json` flag formats all output for script piping and AI agents.
- **Extensible Plugins**:
  - `Importer` and `Exporter` traits registered via `PluginRegistry`.
  - Built-in formats: `json` (native workspace backup/restore) and `todoist` (JSON exports and live REST API import).
  - Idempotent import mappings tracked locally to prevent duplicate entities on repeated runs.
- **Synchronization**: `nyd sync` pushes local changes and pulls updates over WebSockets. Mutations support `--sync` for immediate broadcast.

---

## 4.5 Nix Flake & NixOS Module

The repository includes a comprehensive `flake.nix`:

- **Packages**: `nyd` (CLI) and `nyd-server` (backend).
- **NixOS Service Module**: `services.nyd-server` with options for `port`, `host`, `databaseUrl`, `environmentFile`, `openFirewall`, and automatic user/directory provisioning.
- **Dev Shell**: Preconfigured environment with Rust toolchain, Diesel CLI, PostgreSQL, SQLite, and development tools.
