# 1. NotYetDone (`nyd`) Architecture

`nyd` is a multi-user, local-first replicated task database, CLI, and SDK designed to power task management across CLI, TUI, desktop, mobile, and web environments.

## 1.1 Core Architectural Properties

The system guarantees three independent properties:

1. **Offline-First Operation**: Every device reads and mutates its local SQLite + Automerge replica with sub-millisecond latency and zero network dependency.
2. **Multi-User Collaboration & Access Control**: Multiple users concurrently edit shared workspaces, projects, and tasks, enforced by server-side workspace role-based access control (RBAC).
3. **Automatic Convergence**: Concurrent edits—including character-level Markdown descriptions, tag/assignee sets, and task ordering—converge deterministically across all replicas without silent data loss.

## 1.2 Dual-State Model: Replicated CRDTs vs. Derived SQL Projections

```
                  +-------------------------------------------------+
                  |      Synchronization & Collaboration Server     |
                  |  AuthN/AuthZ · Automerge Sync · PostgreSQL/SQLite|
                  +--------+-------------------------------+--------+
                           |                               |
          WebSocket Sync   |                               |  REST / OpenAPI
       (Multiplexed CRDT)  |                               |  & GraphQL API
                           v                               v
        +------------------------------------+   +--------------------+
        |       Client Replica (nyd-sdk)     |   |   External Tools   |
        |   Rust · Python/C (UniFFI) · CLI   |   |  Home Assistant    |
        |   Single-File SQLite (CRDT + SQL)  |   |  Webhooks · Search |
        +------------------------------------+   +--------------------+
```

`nyd` strictly separates **replicated state** from **derived state**:

| State Category | Representation | Role |
| :--- | :--- | :--- |
| **Replicated State (Authoritative)** | Automerge documents (`TaskDocument`, `ProjectDocument`, `TagDocument`, `CommentDocument`) and their causal change DAG | Determines the converged state of every entity across all replicas. |
| **Derived State (Disposable & Rebuildable)** | Relational tables (`task_index`, `project_index`, `tag_index`, `task_tags`) and full-text search indexes (`fts5` on SQLite, `tsvector` on PostgreSQL) | Enables fast relational filtering, sorting, hierarchy traversal, and full-text search. |

### The Golden Invariant
> **Never mutate a SQL projection table directly to record a user or integration change.**
> Every write—whether originating from an offline SDK method call, the `nyd` CLI, a REST `PATCH /v1/tasks/{id}`, or a GraphQL `updateTask` mutation—must first be applied as an Automerge document transaction. The SQL projection is then updated synchronously inside the same database transaction by projecting the converged Automerge document state.

## 1.3 Multi-User Workspaces & Authorization

### Workspace Hierarchy
```
User
 ├── Workspace A (Role: Editor)
 │    ├── Project 1
 │    │    ├── Project 1.1
 │    │    └── Project 1.2
 │    └── Project 2
 │
 └── Workspace B (Role: Viewer)
      └── Project 3
```

A **Workspace** is the primary authorization boundary and synchronization scope.

### Role Permissions

| Role | Read & Sync Down | Create/Edit Entities | Manage Members | Delete Workspace |
| :--- | :---: | :---: | :---: | :---: |
| `Owner` | Yes | Yes | Yes (All roles) | Yes |
| `Admin` | Yes | Yes | Yes (Admin/Editor/Viewer) | No |
| `Editor` | Yes | Yes | No | No |
| `Viewer` | Yes | No | No | No |

### Why Authorization is Not a CRDT
CRDTs guarantee state convergence, not permission enforcement. Therefore:
- Workspace membership (`workspace_members`) is stored in authoritative database tables on the server (PostgreSQL or SQLite), not in client-editable CRDT documents.
- Every incoming WebSocket sync frame containing non-empty Automerge changes is verified against the authenticated user's current role in the target document's workspace before persisting.
- `workspace_id` on a document is **immutable** after creation, preventing an attacker from moving a document across workspace boundaries.

## 1.4 Workspace Crates & Modules

The repository is organized into modular layers:

1. **`nyd-core`**: Pure domain models, Automerge document schemas, diff-to-splice collaborative text helpers, fractional indexing (`sort_key`), recurrence rule engine, delete-wins lifecycle logic, deterministic project hierarchy cycle resolution, and the two-tier multiplexed Automerge sync protocol. Zero network or SQL dependencies.
2. **`nyd-sdk`**: Local-first client library combining `nyd-core` with single-file SQLite persistence and query engine (including FTS5), background WebSocket synchronization, and Mozilla `uniffi` exports for Python, C, Swift, and Kotlin.
3. **`nyd-server`**: Multi-user synchronization and integration server providing WebSocket CRDT sync, workspace RBAC, transactional projection indexing via Diesel (PostgreSQL and SQLite), REST/OpenAPI endpoints, GraphQL schema, and bundled Web UI.
4. **`nyd-cli`**: Command-line binary (`nyd`) featuring task, project, workspace, auth, sync, and plugin-based import/export commands (`json`, `todoist`).
5. **`web`**: React + Vite progressive web application with offline support and responsive UI.
