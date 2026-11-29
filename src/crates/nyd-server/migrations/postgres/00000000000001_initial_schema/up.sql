CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    email TEXT UNIQUE,
    password_hash TEXT,
    default_workspace_id TEXT NOT NULL,
    created_at TEXT NOT NULL,
    is_admin INTEGER NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS api_tokens (
    token_hash TEXT PRIMARY KEY,
    token_prefix TEXT NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    created_at TEXT NOT NULL,
    revoked_at TEXT
);

CREATE TABLE IF NOT EXISTS workspaces (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    current_seq BIGINT NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS workspace_members (
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL,
    role TEXT NOT NULL,
    PRIMARY KEY (workspace_id, user_id)
);

CREATE TABLE IF NOT EXISTS documents (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    entity_type TEXT NOT NULL,
    automerge_bytes BYTEA NOT NULL,
    last_workspace_seq BIGINT NOT NULL
);

CREATE TABLE IF NOT EXISTS project_index (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NOT NULL,
    raw_parent_id TEXT,
    effective_parent_id TEXT,
    has_cycle_conflict INTEGER NOT NULL DEFAULT 0,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL,
    priority INTEGER,
    sort_key TEXT NOT NULL,
    deleted INTEGER NOT NULL DEFAULT 0,
    last_workspace_seq BIGINT NOT NULL,
    foreign_sync_ids_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE IF NOT EXISTS task_index (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NOT NULL,
    project_id TEXT,
    section_id TEXT,
    parent_task_id TEXT,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL,
    is_completed INTEGER NOT NULL DEFAULT 0,
    priority INTEGER,
    sort_key TEXT NOT NULL,
    day_order INTEGER,
    is_collapsed INTEGER NOT NULL DEFAULT 0,
    creator_id TEXT,
    assignee_id TEXT,
    assigner_id TEXT,
    completed_by_id TEXT,
    start_date TEXT,
    due_date TEXT,
    due_json TEXT,
    deadline_json TEXT,
    duration_json TEXT,
    completed_at TEXT,
    url TEXT,
    created_at TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL DEFAULT '',
    deleted INTEGER NOT NULL DEFAULT 0,
    last_workspace_seq BIGINT NOT NULL,
    foreign_sync_ids_json TEXT NOT NULL DEFAULT '{}'
);

CREATE TABLE IF NOT EXISTS task_tags (
    task_id TEXT NOT NULL,
    tag_id TEXT NOT NULL,
    PRIMARY KEY (task_id, tag_id)
);

CREATE TABLE IF NOT EXISTS task_labels (
    task_id TEXT NOT NULL,
    label TEXT NOT NULL,
    PRIMARY KEY (task_id, label)
);

CREATE TABLE IF NOT EXISTS task_assignees (
    task_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    PRIMARY KEY (task_id, user_id)
);

CREATE TABLE IF NOT EXISTS workspace_labels (
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    color TEXT,
    PRIMARY KEY (workspace_id, name)
);

CREATE TABLE IF NOT EXISTS server_config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS entity_foreign_ids (
    workspace_id TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    service TEXT NOT NULL,
    foreign_id TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    raw_json TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (workspace_id, entity_type, service, foreign_id)
);

CREATE INDEX IF NOT EXISTS idx_entity_foreign_ids_lookup
    ON entity_foreign_ids (workspace_id, entity_type, service, foreign_id);

CREATE INDEX IF NOT EXISTS idx_entity_foreign_ids_reverse
    ON entity_foreign_ids (workspace_id, entity_id);
