pub mod client;
pub mod error;
pub mod sqlite;
pub mod types;

uniffi::setup_scaffolding!();

pub use client::NydClient;
pub use error::SdkError;
pub use types::{
    CreateProjectInput, CreateTaskInput, ImportMappingEntry, ProjectView, SavedFilterView,
    SyncResult, TaskDeadlineView, TaskDueView, TaskDurationView, TaskFilter, TaskView,
    UpdateProjectInput, UpdateTaskInput,
};

#[cfg(test)]
use uuid::Uuid;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sdk_local_crud_reorder_fts_and_hierarchy_cte() {
        let ws_id = Uuid::new_v4().to_string();
        let actor_id = Uuid::new_v4().to_string();
        let tag_finance = Uuid::new_v4().to_string();

        let client = NydClient::open_in_memory(actor_id).unwrap();

        let parent_proj = client
            .create_project(CreateProjectInput {
                workspace_id: ws_id.clone(),
                name: "Engineering".into(),
                description: "Root engineering project".into(),
                parent_project_id: None,
                ..Default::default()
            })
            .unwrap();

        let child_proj = client
            .create_project(CreateProjectInput {
                workspace_id: ws_id.clone(),
                name: "Backend CRDT".into(),
                description: "Automerge sync layer".into(),
                parent_project_id: Some(parent_proj.id.clone()),
                ..Default::default()
            })
            .unwrap();

        let t1 = client
            .create_task(CreateTaskInput {
                workspace_id: ws_id.clone(),
                project_id: Some(parent_proj.id.clone()),
                title: "Write architecture docs".into(),
                description: "Document Automerge and SQLite projections".into(),
                priority: Some(1),
                due_date: Some("2026-11-15".into()),
                ..Default::default()
            })
            .unwrap();

        let t2 = client
            .create_task(CreateTaskInput {
                workspace_id: ws_id.clone(),
                project_id: Some(child_proj.id.clone()),
                title: "Implement fractional indexing".into(),
                description: "Replace bathroom plumbing and base62 sort keys".into(),
                priority: Some(2),
                due_date: Some("2026-11-20".into()),
                ..Default::default()
            })
            .unwrap();

        let t3 = client
            .create_task(CreateTaskInput {
                workspace_id: ws_id.clone(),
                project_id: Some(parent_proj.id.clone()),
                title: "Review quarterly budget".into(),
                description: "Prepare finance numbers".into(),
                priority: Some(3),
                due_date: Some("2026-11-25".into()),
                ..Default::default()
            })
            .unwrap();

        // Tag t3 with finance
        client
            .update_task(UpdateTaskInput {
                workspace_id: ws_id.clone(),
                task_id: t3.id.clone(),
                add_tags: vec![tag_finance.clone()],
                ..Default::default()
            })
            .unwrap();

        // Reorder t3 before t1 in parent_proj
        let t3_reordered = client
            .reorder_task(ws_id.clone(), t3.id.clone(), None, Some(t1.id.clone()))
            .unwrap();
        assert!(t3_reordered.sort_key < t1.sort_key);

        let direct_tasks = client
            .query_tasks(TaskFilter {
                workspace_id: ws_id.clone(),
                include_deleted: false,
                filter: Some(format!("project:`{}`", parent_proj.id)),
            })
            .unwrap();
        assert_eq!(direct_tasks.len(), 2);
        assert_eq!(direct_tasks[0].id, t3.id);
        assert_eq!(direct_tasks[1].id, t1.id);

        // Query parent_proj WITH descendants -> includes t2 in child_proj!
        let tree_tasks = client
            .query_tasks(TaskFilter {
                workspace_id: ws_id.clone(),
                include_deleted: false,
                filter: Some(format!("projects:`{}`", parent_proj.id)),
            })
            .unwrap();
        assert_eq!(tree_tasks.len(), 3);

        // FTS5 search
        let fts_hits = client
            .search_tasks(ws_id.clone(), "plumbing".into())
            .unwrap();
        assert_eq!(fts_hits.len(), 1);
        assert_eq!(fts_hits[0].id, t2.id);

        // Rich filter_tasks (@@Engineering includes child_proj)
        let filtered = client
            .filter_tasks(ws_id.clone(), "@@Engineering & priority:1, 2".into())
            .unwrap();
        assert_eq!(filtered.len(), 2);

        // Saved filters CRUD
        let saved = client
            .create_saved_filter(
                ws_id.clone(),
                "Eng High".into(),
                "@@Engineering & priority:1".into(),
                Some("#3b82f6".into()),
            )
            .unwrap();
        assert_eq!(client.list_saved_filters(ws_id.clone()).unwrap().len(), 1);
        let saved2 = client
            .create_saved_filter(
                ws_id.clone(),
                "Second Filter".into(),
                "p2".into(),
                None,
            )
            .unwrap();
        let new_sk = nyd_core::fractional_index_between(None, Some(&saved.sort_key)).unwrap();
        client
            .reorder_saved_filter(ws_id.clone(), saved2.id.clone(), new_sk)
            .unwrap();
        let ordered_filters = client.list_saved_filters(ws_id.clone()).unwrap();
        assert_eq!(ordered_filters[0].id, saved2.id);
        assert_eq!(ordered_filters[1].id, saved.id);
        assert!(client.delete_saved_filter(ws_id.clone(), saved2.id).unwrap());
        let from_saved = client.filter_tasks(ws_id.clone(), saved.query).unwrap();
        assert_eq!(from_saved.len(), 1);
        assert_eq!(from_saved[0].id, t1.id);
        assert!(client.delete_saved_filter(ws_id.clone(), saved.id).unwrap());
        assert!(client.list_saved_filters(ws_id).unwrap().is_empty());
    }

    #[test]
    fn test_legacy_sqlite_schema_migrates_to_v2() {
        let dir = std::env::temp_dir().join(format!("nyd_sdk_mig_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("legacy.db");

        // Create a pre-versioned (user_version = 0) database missing newer columns
        {
            let conn = rusqlite::Connection::open(&db_path).unwrap();
            conn.execute_batch(
                "CREATE TABLE project_index (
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
                     deleted INTEGER NOT NULL DEFAULT 0
                 );
                 CREATE TABLE task_index (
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
                     deleted INTEGER NOT NULL DEFAULT 0
                 );",
            )
            .unwrap();
        }

        let actor_id = uuid::Uuid::new_v4().to_string();
        let client = NydClient::open(db_path.to_str().unwrap().to_string(), actor_id).unwrap();
        let ws_id = uuid::Uuid::new_v4().to_string();
        let proj = client
            .create_project(CreateProjectInput {
                workspace_id: ws_id.clone(),
                name: "Migrated".into(),
                ..Default::default()
            })
            .unwrap();
        let task = client
            .create_task(CreateTaskInput {
                workspace_id: ws_id,
                project_id: Some(proj.id),
                title: "Migrated task".into(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(task.title, "Migrated task");

        let conn = rusqlite::Connection::open(&db_path).unwrap();
        let ver: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(ver, 3);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
