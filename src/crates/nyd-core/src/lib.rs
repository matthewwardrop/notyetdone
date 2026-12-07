pub mod document;
pub mod dto;
pub mod filter;
pub mod fractional_index;
pub mod hierarchy;
pub mod plugins;
pub mod recurrence;
pub mod sync;

use thiserror::Error;

pub use document::{
    extract_primary_foreign_id, inspect_document_metadata, DeletionRecord, DurationUnit, EntityType, ProjectDocument,
    ProjectState, ProjectStatus, TaskCompletionResult, TaskDeadline, TaskDocument, TaskDue, TaskDuration, TaskState,
    TaskStatus, CURRENT_SCHEMA_VERSION,
};
pub use dto::{
    CreateProjectInput, CreateTaskInput, ProjectView, SyncEntityStore, TaskDeadlineView,
    TaskDueView, TaskDurationView, TaskView, UpdateProjectInput, UpdateTaskInput,
};
pub use filter::{
    evaluate_filter, parse_filter, parse_human_date, parse_human_date_with_tz, DateQualifier,
    FieldKey, FilterContext, FilterError, FilterExpr, ParsedDate,
};
pub use fractional_index::fractional_index_between;
pub use hierarchy::{
    resolve_project_hierarchy, ProjectHierarchyNode, ResolvedProjectHierarchy,
};
pub use recurrence::{calculate_next_occurrence, RecurrenceFrequency, RecurrenceRule};
pub use sync::{DirtyDocRef, PeerSyncSession, SyncError, SyncWireMessage};

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Automerge error: {0}")]
    Automerge(#[from] automerge::AutomergeError),
    #[error("Invalid fractional index: {0}")]
    InvalidFractionalIndex(String),
    #[error("Schema error: {0}")]
    SchemaError(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use uuid::Uuid;

    #[test]
    fn test_collaborative_markdown_diff_to_splice_and_merge() {
        let ws_id = Uuid::new_v4();
        let task_id = Uuid::new_v4();

        let mut doc_a = TaskDocument::new(
            task_id,
            ws_id,
            "Fix bathroom",
            "Replace the bathroom plumbing.",
            "V",
            "2026-11-09T10:00:00Z",
        )
        .unwrap();

        let mut doc_b = doc_a.fork();

        // User A updates description via whole-string diff-to-splice
        doc_a
            .update_description(
                "Replace the bathroom plumbing and fittings.",
                "2026-11-09T10:01:00Z",
            )
            .unwrap();

        // User B concurrently updates description via whole-string diff-to-splice
        doc_b
            .update_description(
                "Replace the bathroom plumbing before December.",
                "2026-11-09T10:01:05Z",
            )
            .unwrap();

        // Merge both ways
        let mut doc_a_merged = doc_a.clone();
        doc_a_merged.merge(&mut doc_b.clone()).unwrap();

        let mut doc_b_merged = doc_b.clone();
        doc_b_merged.merge(&mut doc_a.clone()).unwrap();

        let state_a = doc_a_merged.state().unwrap();
        let state_b = doc_b_merged.state().unwrap();

        // Both replicas converge to the exact same text
        assert_eq!(state_a, state_b);
        // Both concurrent insertions survive!
        assert!(
            state_a.description.contains("and fittings"),
            "merged description missing 'and fittings': {}",
            state_a.description
        );
        assert!(
            state_a.description.contains("before December"),
            "merged description missing 'before December': {}",
            state_a.description
        );
    }

    #[test]
    fn test_task_fields_roundtrip_and_concurrent_merge() {
        let ws_id = Uuid::new_v4();
        let task_id = Uuid::new_v4();
        let proj_id = Uuid::new_v4();
        let section_id = Uuid::new_v4();
        let parent_id = Uuid::new_v4();
        let creator_id = Uuid::new_v4();
        let assignee_id = Uuid::new_v4();
        let assigner_id = Uuid::new_v4();

        let mut doc_a = TaskDocument::new(
            task_id,
            ws_id,
            "Review quarterly budget",
            "Check numbers with finance team",
            "V",
            "2026-11-09T12:00:00Z",
        )
        .unwrap();

        doc_a.set_project_id(Some(proj_id), "2026-11-09T12:00:00Z").unwrap();
        doc_a.set_section_id(Some(section_id), "2026-11-09T12:00:00Z").unwrap();
        doc_a.set_parent_task_id(Some(parent_id), "2026-11-09T12:00:00Z").unwrap();
        doc_a.set_creator_id(Some(creator_id), "2026-11-09T12:00:00Z").unwrap();
        doc_a.set_priority(Some(3), "2026-11-09T12:00:00Z").unwrap();
        doc_a.set_day_order(Some(2), "2026-11-09T12:00:00Z").unwrap();
        doc_a.set_collapsed(true, "2026-11-09T12:00:00Z").unwrap();
        doc_a
            .set_url(
                Some("https://example.com/task/2995104339"),
                "2026-11-09T12:00:00Z",
            )
            .unwrap();

        let mut doc_b = doc_a.fork();

        // Replica A sets `due` schedule, `duration`, and adds label "Finance"
        doc_a
            .set_due(
                Some(&TaskDue {
                    date: "2026-11-10".into(),
                    datetime: Some("2026-11-10T14:00:00Z".into()),
                    timezone: Some("America/New_York".into()),
                    string: Some("tomorrow at 9am".into()),
                    lang: Some("en".into()),
                    is_recurring: false,
                }),
                "2026-11-09T12:01:00Z",
            )
            .unwrap();
        doc_a
            .set_duration(
                Some(&TaskDuration {
                    amount: 45,
                    unit: DurationUnit::Minute,
                }),
                "2026-11-09T12:01:00Z",
            )
            .unwrap();
        doc_a.add_label("Finance", "2026-11-09T12:01:00Z").unwrap();

        // Replica B concurrently sets `deadline`, assigns the task, adds label "Q4", and marks completed
        doc_b
            .set_deadline(
                Some(&TaskDeadline {
                    date: "2026-11-15".into(),
                    lang: Some("en".into()),
                }),
                "2026-11-09T12:01:05Z",
            )
            .unwrap();
        doc_b
            .set_assignment(Some(assignee_id), Some(assigner_id), "2026-11-09T12:01:05Z")
            .unwrap();
        doc_b.add_label("Q4", "2026-11-09T12:01:05Z").unwrap();
        doc_b
            .set_completed(true, Some(assignee_id), "2026-11-09T12:02:00Z")
            .unwrap();

        doc_a.merge(&mut doc_b).unwrap();
        let st = doc_a.state().unwrap();

        assert_eq!(st.title, "Review quarterly budget");
        assert_eq!(st.project_id, Some(proj_id));
        assert_eq!(st.section_id, Some(section_id));
        assert_eq!(st.parent_task_id, Some(parent_id));
        assert_eq!(st.creator_id, Some(creator_id));
        assert_eq!(st.assignee_id, Some(assignee_id));
        assert_eq!(st.assigner_id, Some(assigner_id));
        assert_eq!(st.completed_by_id, Some(assignee_id));
        assert!(st.is_completed);
        assert_eq!(st.status, TaskStatus::Done);
        assert_eq!(st.day_order, Some(2));
        assert!(st.is_collapsed);
        assert_eq!(
            st.due,
            Some(TaskDue {
                date: "2026-11-10".into(),
                datetime: Some("2026-11-10T14:00:00Z".into()),
                timezone: Some("America/New_York".into()),
                string: Some("tomorrow at 9am".into()),
                lang: Some("en".into()),
                is_recurring: false,
            })
        );
        assert_eq!(
            st.deadline,
            Some(TaskDeadline {
                date: "2026-11-15".into(),
                lang: Some("en".into()),
            })
        );
        assert_eq!(
            st.duration,
            Some(TaskDuration {
                amount: 45,
                unit: DurationUnit::Minute,
            })
        );
        assert!(st.labels.contains("Finance"));
        assert!(st.labels.contains("Q4"));
        assert_eq!(
            st.url.as_deref(),
            Some("https://example.com/task/2995104339")
        );
    }

    #[test]
    fn test_add_wins_orset_tags() {
        let ws_id = Uuid::new_v4();
        let task_id = Uuid::new_v4();
        let tag_finance = Uuid::new_v4();

        let mut doc_a = TaskDocument::new(
            task_id,
            ws_id,
            "Budget review",
            "",
            "V",
            "2026-11-09T10:00:00Z",
        )
        .unwrap();
        doc_a.add_tag(tag_finance, "2026-11-09T10:00:01Z").unwrap();

        let mut doc_b = doc_a.fork();

        // Replica A removes the tag while Replica B concurrently re-adds the tag
        doc_a
            .remove_tag(tag_finance, "2026-11-09T10:02:00Z")
            .unwrap();
        doc_b.add_tag(tag_finance, "2026-11-09T10:02:01Z").unwrap();

        doc_a.merge(&mut doc_b).unwrap();
        let state = doc_a.state().unwrap();
        assert!(
            state.tags.contains(&tag_finance),
            "Concurrent add + remove must resolve in favor of add (OR-Set semantics)"
        );
    }

    #[test]
    fn test_delete_wins_lifecycle_over_concurrent_edit_and_restore() {
        let ws_id = Uuid::new_v4();
        let task_id = Uuid::new_v4();
        let user_a = Uuid::new_v4();
        let user_b = Uuid::new_v4();

        let mut doc_a = TaskDocument::new(
            task_id,
            ws_id,
            "Draft proposal",
            "Initial",
            "V",
            "2026-11-09T10:00:00Z",
        )
        .unwrap();

        // Initial deletion observed by both A and B
        doc_a
            .delete_task(user_a, Some("Obsolete"), "2026-11-09T10:01:00Z")
            .unwrap();
        let mut doc_b = doc_a.fork();

        // User A restores the task, while User B concurrently issues a new deletion
        doc_a.restore_task("2026-11-09T10:02:00Z").unwrap();
        doc_b
            .delete_task(user_b, Some("Definitely obsolete"), "2026-11-09T10:02:05Z")
            .unwrap();

        doc_a.merge(&mut doc_b).unwrap();
        let state = doc_a.state().unwrap();
        assert!(
            state.is_deleted(),
            "Concurrent delete must win over restore of an older deletion"
        );
        assert_eq!(state.deletions.len(), 1);
    }

    #[test]
    fn test_concurrent_project_moves_cycle_detection_and_convergence() {
        let ws_id = Uuid::new_v4();
        let proj_x_id = Uuid::from_u128(100);
        let proj_y_id = Uuid::from_u128(200);

        let mut proj_x_a = ProjectDocument::new(
            proj_x_id,
            ws_id,
            "Project X",
            "",
            None,
            "V",
            "2026-11-09T10:00:00Z",
        )
        .unwrap();
        let mut proj_y_a = ProjectDocument::new(
            proj_y_id,
            ws_id,
            "Project Y",
            "",
            None,
            "W",
            "2026-11-09T10:00:00Z",
        )
        .unwrap();

        let mut proj_x_b = proj_x_a.fork();
        let mut proj_y_b = proj_y_a.fork();

        // Replica A moves Project X under Project Y
        proj_x_a
            .set_parent_project_id(Some(proj_y_id), "2026-11-09T10:05:00Z")
            .unwrap();

        // Replica B concurrently moves Project Y under Project X
        proj_y_b
            .set_parent_project_id(Some(proj_x_id), "2026-11-09T10:05:00Z")
            .unwrap();

        // Synchronize documents between A and B
        proj_x_a.merge(&mut proj_x_b).unwrap();
        proj_x_b.merge(&mut proj_x_a.clone()).unwrap();

        proj_y_a.merge(&mut proj_y_b).unwrap();
        proj_y_b.merge(&mut proj_y_a.clone()).unwrap();

        let resolved_a = resolve_project_hierarchy(&[
            proj_x_a.state().unwrap().to_hierarchy_node(),
            proj_y_a.state().unwrap().to_hierarchy_node(),
        ]);
        let resolved_b = resolve_project_hierarchy(&[
            proj_y_b.state().unwrap().to_hierarchy_node(),
            proj_x_b.state().unwrap().to_hierarchy_node(),
        ]);

        assert_eq!(resolved_a, resolved_b);

        // Exactly one of the two projects must have its parent suppressed to break the cycle
        let conflicts = resolved_a
            .values()
            .filter(|n| n.has_cycle_conflict)
            .count();
        assert_eq!(conflicts, 1);
    }

    #[derive(Debug, Clone)]
    enum Op {
        SetTitle(usize, String),
        SetPriority(usize, Option<i16>),
        AppendDesc(usize, String),
        AddTag(usize, u128),
        RemoveTag(usize, u128),
        Sync(usize, usize),
    }

    proptest! {
        #[test]
        fn prop_multi_replica_convergence(
            ops in prop::collection::vec(
                prop_oneof![
                    (0..3usize, "[a-zA-Z0-9 ]{1,12}").prop_map(|(r, s)| Op::SetTitle(r, s)),
                    (0..3usize, prop::option::of(1..5i16)).prop_map(|(r, p)| Op::SetPriority(r, p)),
                    (0..3usize, "[a-z]{1,6}").prop_map(|(r, s)| Op::AppendDesc(r, s)),
                    (0..3usize, 1..4u128).prop_map(|(r, t)| Op::AddTag(r, t)),
                    (0..3usize, 1..4u128).prop_map(|(r, t)| Op::RemoveTag(r, t)),
                    (0..3usize, 0..3usize).prop_map(|(a, b)| Op::Sync(a, b)),
                ],
                1..40
            )
        ) {
            let ws_id = Uuid::from_u128(1);
            let task_id = Uuid::from_u128(2);
            let mut base = TaskDocument::new(
                task_id,
                ws_id,
                "Initial",
                "Base text",
                "V",
                "2026-11-09T00:00:00Z",
            ).unwrap();

            let r1 = base.fork();
            let r2 = base.fork();
            let mut replicas = vec![base, r1, r2];

            for op in ops {
                match op {
                    Op::SetTitle(r, title) => {
                        replicas[r].set_title(&title, "2026-11-09T01:00:00Z").unwrap();
                    }
                    Op::SetPriority(r, prio) => {
                        replicas[r].set_priority(prio, "2026-11-09T01:00:00Z").unwrap();
                    }
                    Op::AppendDesc(r, suffix) => {
                        let current = replicas[r].state().unwrap().description;
                        let next = format!("{current} {suffix}");
                        replicas[r].update_description(&next, "2026-11-09T01:00:00Z").unwrap();
                    }
                    Op::AddTag(r, tag_num) => {
                        replicas[r].add_tag(Uuid::from_u128(tag_num), "2026-11-09T01:00:00Z").unwrap();
                    }
                    Op::RemoveTag(r, tag_num) => {
                        replicas[r].remove_tag(Uuid::from_u128(tag_num), "2026-11-09T01:00:00Z").unwrap();
                    }
                    Op::Sync(a, b) if a != b => {
                        let (left, right) = if a < b {
                            let (l, r) = replicas.split_at_mut(b);
                            (&mut l[a], &mut r[0])
                        } else {
                            let (l, r) = replicas.split_at_mut(a);
                            (&mut r[0], &mut l[b])
                        };
                        left.merge(right).unwrap();
                    }
                    Op::Sync(_, _) => {}
                }
            }

            // Full all-to-all gossip at the end
            for i in 0..3 {
                for j in 0..3 {
                    if i != j {
                        let (left, right) = if i < j {
                            let (l, r) = replicas.split_at_mut(j);
                            (&mut l[i], &mut r[0])
                        } else {
                            let (l, r) = replicas.split_at_mut(i);
                            (&mut r[0], &mut l[j])
                        };
                        left.merge(right).unwrap();
                    }
                }
            }

            let s0 = replicas[0].state().unwrap();
            let s1 = replicas[1].state().unwrap();
            let s2 = replicas[2].state().unwrap();

            prop_assert_eq!(&s0, &s1);
            prop_assert_eq!(&s1, &s2);
        }
    }

    #[test]
    fn test_recurring_task_completion_lifecycle() {
        let ws_id = Uuid::new_v4();
        let task_id = Uuid::new_v4();
        let actor_id = Uuid::new_v4();

        let mut doc = TaskDocument::new(
            task_id,
            ws_id,
            "Daily standup meeting",
            "Prepare team updates",
            "V",
            "2026-11-10T08:00:00Z",
        )
        .unwrap();

        doc.set_due(
            Some(&TaskDue {
                date: "2026-11-10".into(),
                datetime: Some("2026-11-10T09:00:00Z".into()),
                timezone: Some("America/New_York".into()),
                string: Some("every day".into()),
                lang: Some("en".into()),
                is_recurring: true,
            }),
            "2026-11-10T08:00:00Z",
        )
        .unwrap();

        // Complete the task on Nov 10
        let res1 = doc.complete_task(Some(actor_id), "2026-11-10T09:30:00Z").unwrap();
        match res1 {
            TaskCompletionResult::Rescheduled { next_due, .. } => {
                assert_eq!(next_due.date, "2026-11-11");
                assert_eq!(next_due.datetime, Some("2026-11-11T09:00:00Z".into()));
                assert!(next_due.is_recurring);
            }
            TaskCompletionResult::Completed => panic!("Expected task to be rescheduled!"),
        }

        let st1 = doc.state().unwrap();
        assert!(!st1.is_completed);
        assert_eq!(st1.status, TaskStatus::Todo);
        assert_eq!(st1.due.as_ref().unwrap().date, "2026-11-11");
        assert!(st1.recurrence_id.is_some());
        let rec_id = st1.recurrence_id.unwrap();

        // Complete again on Nov 11
        let res2 = doc.complete_task(Some(actor_id), "2026-11-11T09:15:00Z").unwrap();
        match res2 {
            TaskCompletionResult::Rescheduled { next_due, .. } => {
                assert_eq!(next_due.date, "2026-11-12");
            }
            TaskCompletionResult::Completed => panic!("Expected task to be rescheduled!"),
        }

        let st2 = doc.state().unwrap();
        assert!(!st2.is_completed);
        assert_eq!(st2.status, TaskStatus::Todo);
        assert_eq!(st2.due.as_ref().unwrap().date, "2026-11-12");
        assert_eq!(st2.recurrence_id, Some(rec_id)); // Recurrence ID is preserved across occurrences
    }

    #[test]
    fn test_recurring_task_with_deadline_relative_difference() {
        let ws_id = Uuid::new_v4();
        let task_id = Uuid::new_v4();
        let actor_id = Uuid::new_v4();
        let mut doc = TaskDocument::new(
            task_id,
            ws_id,
            "Recurring Task with Deadline",
            "Maintain relative difference",
            "V",
            "2026-11-10T08:00:00Z",
        )
        .unwrap();

        // Due: 2026-11-10, every week
        // Deadline: 2026-11-13 (+3 days after due date)
        doc.set_due(
            Some(&TaskDue {
                date: "2026-11-10".into(),
                datetime: None,
                timezone: None,
                string: Some("every week".into()),
                lang: Some("en".into()),
                is_recurring: true,
            }),
            "2026-11-10T08:00:00Z",
        )
        .unwrap();

        doc.set_deadline(
            Some(&TaskDeadline {
                date: "2026-11-13".into(),
                lang: Some("en".into()),
            }),
            "2026-11-10T08:00:00Z",
        )
        .unwrap();

        // Complete task on Nov 10
        let res1 = doc.complete_task(Some(actor_id), "2026-11-10T10:00:00Z").unwrap();
        match res1 {
            TaskCompletionResult::Rescheduled {
                next_due,
                next_deadline,
                completed_copy,
            } => {
                assert_eq!(next_due.date, "2026-11-17");
                assert_eq!(
                    next_deadline,
                    Some(TaskDeadline {
                        date: "2026-11-20".into(), // exactly +3 days from 2026-11-17!
                        lang: Some("en".into()),
                    })
                );
                let copy = completed_copy.expect("Expected completed copy document");
                let copy_state = copy.state().unwrap();
                assert!(copy_state.is_completed);
                assert_eq!(copy_state.status, TaskStatus::Done);
                assert_eq!(copy_state.due.unwrap().date, "2026-11-10");
                assert_eq!(copy_state.deadline.unwrap().date, "2026-11-13");
            }
            TaskCompletionResult::Completed => panic!("Expected rescheduled!"),
        }

        let st1 = doc.state().unwrap();
        assert_eq!(st1.due.unwrap().date, "2026-11-17");
        assert_eq!(st1.deadline.unwrap().date, "2026-11-20");

        // Complete again on Nov 17
        let res2 = doc.complete_task(Some(actor_id), "2026-11-17T10:00:00Z").unwrap();
        match res2 {
            TaskCompletionResult::Rescheduled {
                next_due,
                next_deadline,
                completed_copy,
            } => {
                assert_eq!(next_due.date, "2026-11-24");
                assert_eq!(
                    next_deadline,
                    Some(TaskDeadline {
                        date: "2026-11-27".into(), // exactly +3 days from 2026-11-24!
                        lang: Some("en".into()),
                    })
                );
                let copy2 = completed_copy.expect("Expected completed copy document");
                let copy2_state = copy2.state().unwrap();
                assert!(copy2_state.is_completed);
                assert_eq!(copy2_state.status, TaskStatus::Done);
                assert_eq!(copy2_state.due.unwrap().date, "2026-11-17");
                assert_eq!(copy2_state.deadline.unwrap().date, "2026-11-20");
            }
            TaskCompletionResult::Completed => panic!("Expected rescheduled!"),
        }

        let st2 = doc.state().unwrap();
        assert_eq!(st2.due.unwrap().date, "2026-11-24");
        assert_eq!(st2.deadline.unwrap().date, "2026-11-27");
    }

    #[test]
    fn test_foreign_sync_ids_and_concurrent_merge() {
        let ws_id = Uuid::new_v4();
        let task_id = Uuid::new_v4();
        let now = "2026-11-15T00:00:00Z";

        let mut doc_a = TaskDocument::new(
            task_id,
            ws_id,
            "Sync task",
            "Description",
            "V",
            now,
        ).unwrap();

        // Test primary ID extraction
        assert_eq!(
            extract_primary_foreign_id(&serde_json::json!("12345")),
            Some("12345".to_string())
        );
        assert_eq!(
            extract_primary_foreign_id(&serde_json::json!(67890)),
            Some("67890".to_string())
        );
        assert_eq!(
            extract_primary_foreign_id(&serde_json::json!({
                "id": "td_999",
                "account": "personal"
            })),
            Some("td_999".to_string())
        );
        assert_eq!(
            extract_primary_foreign_id(&serde_json::json!({ "name": "no id field" })),
            None
        );

        // Set amazing_todolist sync ID on doc_a
        doc_a.set_foreign_sync_id("amazing_todolist", &serde_json::json!({ "id": "at_123", "v": 1 }), now).unwrap();

        // Fork doc_b from doc_a
        let mut doc_b = TaskDocument::from_bytes(&doc_a.save()).unwrap();

        // doc_a sets super_tracker sync ID
        doc_a.set_foreign_sync_id("super_tracker", &serde_json::json!("st_456"), now).unwrap();

        // doc_b concurrently sets acme_notes sync ID
        doc_b.set_foreign_sync_id("acme_notes", &serde_json::json!({ "id": "an_789" }), now).unwrap();

        // Merge doc_b into doc_a
        doc_a.merge(&mut doc_b).unwrap();

        let state = doc_a.state().unwrap();
        assert_eq!(state.foreign_sync_ids.len(), 3);
        assert_eq!(
            extract_primary_foreign_id(state.foreign_sync_ids.get("amazing_todolist").unwrap()),
            Some("at_123".to_string())
        );
        assert_eq!(
            extract_primary_foreign_id(state.foreign_sync_ids.get("super_tracker").unwrap()),
            Some("st_456".to_string())
        );
        assert_eq!(
            extract_primary_foreign_id(state.foreign_sync_ids.get("acme_notes").unwrap()),
            Some("an_789".to_string())
        );
    }
}
