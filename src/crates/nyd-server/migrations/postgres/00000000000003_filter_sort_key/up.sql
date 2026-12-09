ALTER TABLE workspace_filters ADD COLUMN IF NOT EXISTS sort_key TEXT NOT NULL DEFAULT '';
DROP INDEX IF EXISTS idx_workspace_filters_ws;
CREATE INDEX IF NOT EXISTS idx_workspace_filters_ws
    ON workspace_filters(workspace_id, sort_key, created_at);
