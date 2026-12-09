DROP INDEX IF EXISTS idx_workspace_filters_ws;
CREATE INDEX IF NOT EXISTS idx_workspace_filters_ws
    ON workspace_filters(workspace_id, created_at);
ALTER TABLE workspace_filters DROP COLUMN IF EXISTS sort_key;
