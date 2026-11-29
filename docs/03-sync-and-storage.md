# 3. Synchronization Protocol & Storage Architecture

## 3.1 Two-Tier Multiplexed Synchronization Protocol

Because a workspace may contain 10,000+ individual task, project, tag, and comment documents, initiating a separate Automerge bloom-filter handshake for every document on every reconnect would waste bandwidth and CPU.

NotYetDone uses a **Two-Tier Multiplexed Sync Protocol** over WebSockets (`/v1/ws/sync`):

### Tier 1: Workspace Watermark Negotiation (`SyncHello`)
Every committed change on the server is assigned a monotonically increasing per-workspace sequence number (`workspace_seq: u64`).

1. **Client -> Server (`ClientHello`)**:
   ```json
   {
     "type": "ClientHello",
     "workspace_id": "uuid",
     "last_seen_workspace_seq": 1042,
     "dirty_documents": [
       { "document_id": "uuid-1", "entity_type": "Task" }
     ]
   }
   ```
2. **Server -> Client (`ServerDeltaCatalog`)**:
   - The server queries `documents` where `last_workspace_seq > client.last_seen_workspace_seq`.
   - The union of **server-changed documents** and **client-dirty documents** forms the **Active Sync Set**.
   - Unchanged documents require **zero** Automerge sync messages.

### Tier 2: Per-Document Automerge Sync Loop (`DocSyncFrame`)
For each document in the Active Sync Set:
1. Both peers maintain an in-memory `automerge::sync::State` (optionally cached in SQLite on the client).
2. Peers exchange `DocSyncFrame` messages containing the output of `doc.sync().generate_sync_message(&mut sync_state)`:
   ```json
   {
     "type": "DocSyncFrame",
     "workspace_id": "uuid",
     "document_id": "uuid-1",
     "entity_type": "Task",
     "sync_message_b64": "...",
     "server_workspace_seq": 1049
   }
   ```
3. **Server Durability Guarantee**:
   When the server receives a `DocSyncFrame` that advances a document's heads:
   - It verifies the user has `Owner`, `Admin`, or `Editor` permission on `workspace_id`. (If `Viewer`, frames containing non-empty `changes` are rejected with `403 Forbidden`).
   - It validates that the document's internal `workspace_id` matches the target workspace.
   - Inside a **single database transaction**, the server:
     1. Saves the updated compacted Automerge binary and change log (`documents`, `document_changes`), advancing `workspace_seq`.
     2. Recomputes the entity's SQL projection (`task_index`, `project_index`, etc.), including project cycle detection if `entity_type == Project`.
     3. Commits the transaction **before** sending a `DocSyncAck` or downstream `DocSyncFrame`.

---

## 3.2 Server-Side PostgreSQL Schema

```sql
CREATE TABLE users (
    id UUID PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    email TEXT UNIQUE,
    default_workspace_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE api_tokens (
    token_hash TEXT PRIMARY KEY, -- SHA-256 hex digest of raw `tdb_...` bearer token
    token_prefix TEXT NOT NULL,  -- First 12 chars (e.g. `tdb_a1b2c3d4`) for display/revocation
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at TIMESTAMPTZ
);

CREATE TABLE workspaces (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    current_seq BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE workspace_members (
    workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    user_id UUID NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('Owner', 'Admin', 'Editor', 'Viewer')),
    PRIMARY KEY (workspace_id, user_id)
);

CREATE TABLE documents (
    id UUID PRIMARY KEY,
    workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    entity_type TEXT NOT NULL CHECK (entity_type IN ('Project', 'Task', 'Tag', 'Comment')),
    automerge_bytes BYTEA NOT NULL,
    heads_hash BYTEA NOT NULL,
    last_workspace_seq BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_documents_workspace_seq ON documents(workspace_id, last_workspace_seq);

CREATE TABLE document_changes (
    document_id UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    change_hash BYTEA NOT NULL,
    change_bytes BYTEA NOT NULL,
    workspace_seq BIGINT NOT NULL,
    actor_user_id UUID,
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (document_id, change_hash)
);

-- Derived Relational Projections (Disposable & Rebuildable from documents.automerge_bytes)

CREATE TABLE project_index (
    id UUID PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE,
    workspace_id UUID NOT NULL,
    raw_parent_id UUID,
    effective_parent_id UUID,
    has_cycle_conflict BOOLEAN NOT NULL DEFAULT FALSE,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL,
    priority SMALLINT,
    sort_key TEXT NOT NULL,
    start_date TEXT,
    due_date TEXT,
    deadline TEXT,
    deleted BOOLEAN NOT NULL DEFAULT FALSE,
    last_workspace_seq BIGINT NOT NULL
);

CREATE TABLE task_index (
    id UUID PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE,
    workspace_id UUID NOT NULL,
    project_id UUID,
    section_id UUID,
    parent_task_id UUID,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL,
    is_completed BOOLEAN NOT NULL DEFAULT FALSE,
    priority SMALLINT,
    sort_key TEXT NOT NULL,
    day_order INTEGER,
    is_collapsed BOOLEAN NOT NULL DEFAULT FALSE,
    creator_id UUID,
    assignee_id UUID,
    assigner_id UUID,
    completed_by_id UUID,
    start_date TEXT,
    due_date TEXT,
    due_datetime TEXT,
    due_timezone TEXT,
    due_string TEXT,
    due_lang TEXT,
    due_is_recurring BOOLEAN NOT NULL DEFAULT FALSE,
    deadline_date TEXT,
    deadline_lang TEXT,
    duration_amount INTEGER,
    duration_unit TEXT,
    recurrence_id UUID,
    url TEXT,
    completed_at TEXT,
    deleted BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    last_workspace_seq BIGINT NOT NULL
);

CREATE INDEX idx_task_project_order ON task_index(workspace_id, project_id, sort_key, id) WHERE NOT deleted;
CREATE INDEX idx_task_due_date ON task_index(workspace_id, due_date) WHERE NOT deleted;
CREATE INDEX idx_task_priority ON task_index(workspace_id, priority) WHERE NOT deleted;

CREATE TABLE task_tags (
    task_id UUID NOT NULL REFERENCES task_index(id) ON DELETE CASCADE,
    tag_id UUID NOT NULL,
    PRIMARY KEY (task_id, tag_id)
);

CREATE TABLE task_assignees (
    task_id UUID NOT NULL REFERENCES task_index(id) ON DELETE CASCADE,
    user_id UUID NOT NULL,
    PRIMARY KEY (task_id, user_id)
);
```

---

## 3.3 Client-Side Single-File SQLite Schema (`nyd-sdk`)

Every offline client stores both the authoritative Automerge documents and the local SQL projections inside a **single SQLite database file** configured with `PRAGMA journal_mode = WAL`:

- **`local_documents`**: Stores `(id, workspace_id, entity_type, automerge_bytes, dirty, local_heads, last_synced_heads)`.
- **`workspace_sync_state`**: Stores `(workspace_id, last_seen_workspace_seq)`.
- **Projection Tables**: `project_index`, `task_index`, `tag_index`, `comment_index`, `task_tags`, `task_assignees`.
- **Full-Text Search (`task_fts`)**: SQLite `FTS5` virtual table indexing `title` and `description` for instant offline search (`SELECT ... FROM task_fts WHERE task_fts MATCH ?`).

---

## 3.4 Database Migrations (Diesel for PostgreSQL & SQLite)

Database migrations on `nyd-server` are managed with **Diesel Migrations** (`diesel_migrations::embed_migrations!`), supporting both PostgreSQL and SQLite database backends:

- **Directory Structure**:
  - `src/crates/nyd-server/migrations/postgres/`: PostgreSQL-specific migration scripts.
  - `src/crates/nyd-server/migrations/sqlite/`: SQLite-specific migration scripts.
- **Embedded Migrations**: On server startup, `nyd-server` inspects the configured connection URL and automatically runs all pending embedded migrations matching the target database driver before opening client connections.
- **Adding New Migrations**: Run `./src/crates/nyd-server/migrations/new-migration.sh <migration_name>` to generate paired `up.sql` and `down.sql` templates across both dialects.
