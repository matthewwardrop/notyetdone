pub mod client;
pub mod error;
pub mod sqlite;
pub mod types;

uniffi::setup_scaffolding!();

pub use client::{NydClient, TaskDbClient};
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

        // Rich filter_tasks (##Engineering includes child_proj)
        let filtered = client
            .filter_tasks(ws_id.clone(), "##Engineering & priority:1, 2".into())
            .unwrap();
        assert_eq!(filtered.len(), 2);

        // Saved filters CRUD
        let saved = client
            .create_saved_filter(
                ws_id.clone(),
                "Eng High".into(),
                "##Engineering & priority:1".into(),
                Some("#3b82f6".into()),
            )
            .unwrap();
        assert_eq!(client.list_saved_filters(ws_id.clone()).unwrap().len(), 1);
        let from_saved = client.filter_tasks(ws_id.clone(), saved.query).unwrap();
        assert_eq!(from_saved.len(), 1);
        assert_eq!(from_saved[0].id, t1.id);
        assert!(client.delete_saved_filter(ws_id.clone(), saved.id).unwrap());
        assert!(client.list_saved_filters(ws_id).unwrap().is_empty());
    }
}
