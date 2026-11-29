use std::collections::{BTreeMap, BTreeSet};

use automerge::{transaction::Transactable, AutoCommit, ObjType, ReadDoc, ScalarValue, ROOT};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::automerge::*;
use super::types::*;
use crate::CoreError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskState {
    pub schema_version: u64,
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub project_id: Option<Uuid>,
    pub section_id: Option<Uuid>,
    pub parent_task_id: Option<Uuid>,

    pub title: String,
    pub description: String,

    pub status: TaskStatus,
    pub is_completed: bool,
    pub priority: Option<i16>,
    pub sort_key: String,
    pub day_order: Option<i32>,
    pub is_collapsed: bool,

    pub creator_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    pub assigner_id: Option<Uuid>,
    pub completed_by_id: Option<Uuid>,

    pub start_date: Option<String>,
    pub due: Option<TaskDue>,
    pub deadline: Option<TaskDeadline>,
    pub duration: Option<TaskDuration>,
    pub completed_at: Option<String>,

    pub tags: BTreeSet<Uuid>,
    pub labels: BTreeSet<String>,
    pub assignees: BTreeSet<Uuid>,
    pub custom_fields: BTreeMap<String, String>,
    pub foreign_sync_ids: BTreeMap<String, serde_json::Value>,

    pub recurrence_id: Option<Uuid>,
    pub url: Option<String>,

    pub deletions: BTreeMap<Uuid, DeletionRecord>,
    pub created_at: String,
    pub updated_at: String,
}

impl TaskState {
    pub fn is_deleted(&self) -> bool {
        !self.deletions.is_empty()
    }

    pub fn due_date(&self) -> Option<&str> {
        self.due.as_ref().map(|d| d.date.as_str())
    }

    pub fn deadline_date(&self) -> Option<&str> {
        self.deadline.as_ref().map(|d| d.date.as_str())
    }
}

#[derive(Debug, Clone)]
pub struct TaskDocument {
    doc: AutoCommit,
}

impl TaskDocument {
    pub fn new(
        id: Uuid,
        workspace_id: Uuid,
        title: &str,
        description: &str,
        sort_key: &str,
        now_iso: &str,
    ) -> Result<Self, CoreError> {
        let mut doc = AutoCommit::new();
        doc.put(ROOT, "schema_version", CURRENT_SCHEMA_VERSION)?;
        doc.put(ROOT, "entity_type", EntityType::Task.as_str())?;
        doc.put(ROOT, "id", id.to_string())?;
        doc.put(ROOT, "workspace_id", workspace_id.to_string())?;
        doc.put(ROOT, "project_id", ScalarValue::Null)?;
        doc.put(ROOT, "section_id", ScalarValue::Null)?;
        doc.put(ROOT, "parent_task_id", ScalarValue::Null)?;
        doc.put(ROOT, "title", title)?;

        let desc_obj = doc.put_object(ROOT, "description", ObjType::Text)?;
        doc.splice_text(&desc_obj, 0, 0, description)?;

        doc.put(ROOT, "status", TaskStatus::Todo.as_str())?;
        doc.put(ROOT, "is_completed", false)?;
        doc.put(ROOT, "priority", ScalarValue::Null)?;
        doc.put(ROOT, "sort_key", sort_key)?;
        doc.put(ROOT, "day_order", ScalarValue::Null)?;
        doc.put(ROOT, "is_collapsed", false)?;

        doc.put(ROOT, "creator_id", ScalarValue::Null)?;
        doc.put(ROOT, "assignee_id", ScalarValue::Null)?;
        doc.put(ROOT, "assigner_id", ScalarValue::Null)?;
        doc.put(ROOT, "completed_by_id", ScalarValue::Null)?;

        doc.put(ROOT, "start_date", ScalarValue::Null)?;
        doc.put(ROOT, "due", ScalarValue::Null)?;
        doc.put(ROOT, "deadline", ScalarValue::Null)?;
        doc.put(ROOT, "duration", ScalarValue::Null)?;
        doc.put(ROOT, "completed_at", ScalarValue::Null)?;

        doc.put_object(ROOT, "tags", ObjType::Map)?;
        doc.put_object(ROOT, "labels", ObjType::Map)?;
        doc.put_object(ROOT, "assignees", ObjType::Map)?;
        doc.put_object(ROOT, "custom_fields", ObjType::Map)?;
        doc.put_object(ROOT, "foreign_sync_ids", ObjType::Map)?;
        doc.put(ROOT, "recurrence_id", ScalarValue::Null)?;
        doc.put(ROOT, "url", ScalarValue::Null)?;
        doc.put_object(ROOT, "deletions", ObjType::Map)?;

        doc.put(ROOT, "created_at", now_iso)?;
        doc.put(ROOT, "updated_at", now_iso)?;
        doc.commit();

        Ok(Self { doc })
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CoreError> {
        let doc = AutoCommit::load(bytes)?;
        Ok(Self { doc })
    }

    pub fn save(&mut self) -> Vec<u8> {
        self.doc.save()
    }

    pub fn fork(&mut self) -> Self {
        self.doc.commit();
        Self {
            doc: self.doc.fork(),
        }
    }

    pub fn merge(&mut self, other: &mut Self) -> Result<(), CoreError> {
        self.doc.commit();
        other.doc.commit();
        self.doc.merge(&mut other.doc)?;
        Ok(())
    }

    pub fn doc(&self) -> &AutoCommit {
        &self.doc
    }

    pub fn doc_mut(&mut self) -> &mut AutoCommit {
        &mut self.doc
    }

    pub fn id(&self) -> Result<Uuid, CoreError> {
        let id_str = get_string(&self.doc, &ROOT, "id")?
            .ok_or_else(|| CoreError::SchemaError("missing id on task".into()))?;
        Uuid::parse_str(&id_str).map_err(|e| CoreError::SchemaError(e.to_string()))
    }

    pub fn workspace_id(&self) -> Result<Uuid, CoreError> {
        let ws_str = get_string(&self.doc, &ROOT, "workspace_id")?
            .ok_or_else(|| CoreError::SchemaError("missing workspace_id on task".into()))?;
        Uuid::parse_str(&ws_str).map_err(|e| CoreError::SchemaError(e.to_string()))
    }

    pub fn set_created_at(&mut self, created_at: &str) -> Result<(), CoreError> {
        self.doc.put(ROOT, "created_at", created_at)?;
        Ok(())
    }

    pub fn set_updated_at(&mut self, updated_at: &str) -> Result<(), CoreError> {
        self.doc.put(ROOT, "updated_at", updated_at)?;
        Ok(())
    }

    pub fn set_title(&mut self, title: &str, now_iso: &str) -> Result<(), CoreError> {
        self.doc.put(ROOT, "title", title)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Updates the collaborative `ObjType::Text` description using Automerge's
    /// diff-to-splice (`update_text`), preserving character-level concurrency even when
    /// callers pass a complete updated Markdown string.
    pub fn update_description(&mut self, new_markdown: &str, now_iso: &str) -> Result<(), CoreError> {
        let desc_obj = get_obj_id(&self.doc, &ROOT, "description")?;
        self.doc.update_text(&desc_obj, new_markdown)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Performs a direct character/grapheme-level splice on the collaborative description.
    pub fn splice_description(
        &mut self,
        pos: usize,
        del: isize,
        insert_text: &str,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        let desc_obj = get_obj_id(&self.doc, &ROOT, "description")?;
        self.doc.splice_text(&desc_obj, pos, del, insert_text)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_project_id(
        &mut self,
        project_id: Option<Uuid>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        put_optional_uuid(&mut self.doc, &ROOT, "project_id", project_id)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_section_id(
        &mut self,
        section_id: Option<Uuid>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        put_optional_uuid(&mut self.doc, &ROOT, "section_id", section_id)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_parent_task_id(
        &mut self,
        parent_task_id: Option<Uuid>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        put_optional_uuid(&mut self.doc, &ROOT, "parent_task_id", parent_task_id)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_status(
        &mut self,
        status: TaskStatus,
        completed_at: Option<&str>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        let is_done = status == TaskStatus::Done;
        self.doc.put(ROOT, "status", status.as_str())?;
        self.doc.put(ROOT, "is_completed", is_done)?;
        put_optional_str(&mut self.doc, &ROOT, "completed_at", completed_at)?;
        if !is_done {
            self.doc.put(ROOT, "completed_by_id", ScalarValue::Null)?;
        }
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_completed(
        &mut self,
        is_completed: bool,
        completed_by_id: Option<Uuid>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        let status = if is_completed {
            TaskStatus::Done
        } else {
            TaskStatus::Todo
        };
        self.doc.put(ROOT, "status", status.as_str())?;
        self.doc.put(ROOT, "is_completed", is_completed)?;
        if is_completed {
            self.doc.put(ROOT, "completed_at", now_iso)?;
            put_optional_uuid(&mut self.doc, &ROOT, "completed_by_id", completed_by_id)?;
        } else {
            self.doc.put(ROOT, "completed_at", ScalarValue::Null)?;
            self.doc.put(ROOT, "completed_by_id", ScalarValue::Null)?;
        }
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }

    /// Completes a task. If the task is configured as recurring (`due.is_recurring == true`),
    /// calculates the next occurrence and reschedules the task in place (advancing `due.date`/`due.datetime`,
    /// maintaining `is_completed = false`, `status = TaskStatus::Todo`, recording `last_completed_at`,
    /// and assigning or maintaining `recurrence_id`).
    /// Otherwise, marks the task as completed (`status = TaskStatus::Done`, `is_completed = true`).
    pub fn complete_task(
        &mut self,
        completed_by_id: Option<Uuid>,
        now_iso: &str,
    ) -> Result<TaskCompletionResult, CoreError> {
        let current_due = read_task_due(&self.doc)?;
        let current_deadline = read_task_deadline(&self.doc)?;
        if let Some(due) = current_due {
            if due.is_recurring {
                if let Some(next_due) = crate::recurrence::calculate_next_occurrence(&due, now_iso) {
                    // Read current task state to create the completed archive copy
                    let st = self.state()?;
                    let rec_id = get_optional_uuid(&self.doc, &ROOT, "recurrence_id")?
                        .unwrap_or_else(Uuid::new_v4);
                    self.doc.put(ROOT, "recurrence_id", rec_id.to_string())?;

                    // Build the completed archive copy snapshot
                    let copy_id = Uuid::new_v4();
                    let mut copy_doc = TaskDocument::new(
                        copy_id,
                        st.workspace_id,
                        &st.title,
                        &st.description,
                        &st.sort_key,
                        &st.created_at,
                    )?;
                    copy_doc.set_project_id(st.project_id, now_iso)?;
                    copy_doc.set_section_id(st.section_id, now_iso)?;
                    copy_doc.set_parent_task_id(st.parent_task_id, now_iso)?;
                    copy_doc.set_priority(st.priority, now_iso)?;

                    let mut orig_due = due.clone();
                    orig_due.is_recurring = false;
                    copy_doc.set_due(Some(&orig_due), now_iso)?;
                    if let Some(dl) = &current_deadline {
                        copy_doc.set_deadline(Some(dl), now_iso)?;
                    }
                    if let Some(dur) = &st.duration {
                        copy_doc.set_duration(Some(dur), now_iso)?;
                    }
                    copy_doc.set_recurrence_id(Some(rec_id), now_iso)?;

                    for tag in &st.tags {
                        copy_doc.add_tag(*tag, now_iso)?;
                    }
                    for label in &st.labels {
                        copy_doc.add_label(label, now_iso)?;
                    }
                    for assignee in &st.assignees {
                        copy_doc.add_assignee(*assignee, now_iso)?;
                    }
                    if let Some(primary) = st.assignee_id {
                        copy_doc.set_assignment(Some(primary), st.assigner_id, now_iso)?;
                    }
                    copy_doc.set_status(TaskStatus::Done, Some(now_iso), now_iso)?;
                    copy_doc.set_completed(true, completed_by_id, now_iso)?;

                    // Advance active task to next occurrence
                    self.set_due(Some(&next_due), now_iso)?;

                    // If task had a deadline, maintain relative difference between due date and deadline
                    let next_deadline = if let Some(deadline) = current_deadline {
                        if let (Some(orig_due_date), Some(orig_deadline_date), Some(next_due_date)) = (
                            crate::recurrence::parse_date_string(&due.date),
                            crate::recurrence::parse_date_string(&deadline.date),
                            crate::recurrence::parse_date_string(&next_due.date),
                        ) {
                            let diff_days = (orig_deadline_date - orig_due_date).num_days();
                            let next_deadline_date = next_due_date + chrono::Duration::days(diff_days);
                            let updated_deadline = TaskDeadline {
                                date: next_deadline_date.format("%Y-%m-%d").to_string(),
                                lang: deadline.lang,
                            };
                            self.set_deadline(Some(&updated_deadline), now_iso)?;
                            Some(updated_deadline)
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    self.doc.put(ROOT, "status", TaskStatus::Todo.as_str())?;
                    self.doc.put(ROOT, "is_completed", false)?;
                    self.doc.put(ROOT, "last_completed_at", now_iso)?;
                    self.doc.put(ROOT, "updated_at", now_iso)?;

                    return Ok(TaskCompletionResult::Rescheduled {
                        next_due,
                        next_deadline,
                        completed_copy: Some(Box::new(copy_doc)),
                    });
                }
            }
        }

        self.set_completed(true, completed_by_id, now_iso)?;
        Ok(TaskCompletionResult::Completed)
    }



    pub fn set_priority(&mut self, priority: Option<i16>, now_iso: &str) -> Result<(), CoreError> {
        match priority {
            Some(p) => self.doc.put(ROOT, "priority", i64::from(p))?,
            None => self.doc.put(ROOT, "priority", ScalarValue::Null)?,
        };
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_sort_key(&mut self, sort_key: &str, now_iso: &str) -> Result<(), CoreError> {
        self.doc.put(ROOT, "sort_key", sort_key)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_day_order(
        &mut self,
        day_order: Option<i32>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        match day_order {
            Some(d) => self.doc.put(ROOT, "day_order", i64::from(d))?,
            None => self.doc.put(ROOT, "day_order", ScalarValue::Null)?,
        };
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_collapsed(&mut self, is_collapsed: bool, now_iso: &str) -> Result<(), CoreError> {
        self.doc.put(ROOT, "is_collapsed", is_collapsed)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_creator_id(
        &mut self,
        creator_id: Option<Uuid>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        put_optional_uuid(&mut self.doc, &ROOT, "creator_id", creator_id)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Sets single `assignee_id` and `assigner_id` attribution,
    /// while also maintaining membership in the multi-user `assignees` OR-Set.
    pub fn set_assignment(
        &mut self,
        assignee_id: Option<Uuid>,
        assigner_id: Option<Uuid>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        put_optional_uuid(&mut self.doc, &ROOT, "assignee_id", assignee_id)?;
        put_optional_uuid(&mut self.doc, &ROOT, "assigner_id", assigner_id)?;
        if let Some(uid) = assignee_id {
            let assignees_obj = get_obj_id(&self.doc, &ROOT, "assignees")?;
            self.doc
                .put(&assignees_obj, uid.to_string(), Uuid::new_v4().to_string())?;
        }
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_start_date(
        &mut self,
        start_date: Option<&str>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        put_optional_str(&mut self.doc, &ROOT, "start_date", start_date)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Sets the structured `due` object as a nested Automerge `ObjType::Map`.
    pub fn set_due(&mut self, due: Option<&TaskDue>, now_iso: &str) -> Result<(), CoreError> {
        match due {
            Some(d) => {
                let due_obj = ensure_map_obj(&mut self.doc, &ROOT, "due")?;
                self.doc.put(&due_obj, "date", d.date.as_str())?;
                put_optional_str(&mut self.doc, &due_obj, "datetime", d.datetime.as_deref())?;
                put_optional_str(&mut self.doc, &due_obj, "timezone", d.timezone.as_deref())?;
                put_optional_str(&mut self.doc, &due_obj, "string", d.string.as_deref())?;
                put_optional_str(&mut self.doc, &due_obj, "lang", d.lang.as_deref())?;
                self.doc.put(&due_obj, "is_recurring", d.is_recurring)?;
            }
            None => {
                self.doc.put(ROOT, "due", ScalarValue::Null)?;
            }
        }
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Sets the structured `deadline` object as a nested Automerge `ObjType::Map`.
    pub fn set_deadline(
        &mut self,
        deadline: Option<&TaskDeadline>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        match deadline {
            Some(dl) => {
                let dl_obj = ensure_map_obj(&mut self.doc, &ROOT, "deadline")?;
                self.doc.put(&dl_obj, "date", dl.date.as_str())?;
                put_optional_str(&mut self.doc, &dl_obj, "lang", dl.lang.as_deref())?;
            }
            None => {
                self.doc.put(ROOT, "deadline", ScalarValue::Null)?;
            }
        }
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Sets the structured `duration` (`{ amount, unit }`) as a nested Automerge `ObjType::Map`.
    pub fn set_duration(
        &mut self,
        duration: Option<&TaskDuration>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        match duration {
            Some(dur) => {
                if dur.amount == 0 {
                    return Err(CoreError::SchemaError(
                        "TaskDuration.amount must be greater than zero".into(),
                    ));
                }
                let dur_obj = ensure_map_obj(&mut self.doc, &ROOT, "duration")?;
                self.doc.put(&dur_obj, "amount", u64::from(dur.amount))?;
                self.doc.put(&dur_obj, "unit", dur.unit.as_str())?;
            }
            None => {
                self.doc.put(ROOT, "duration", ScalarValue::Null)?;
            }
        }
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Convenience helper for setting simple date strings.
    pub fn set_dates(
        &mut self,
        start_date: Option<&str>,
        due_date: Option<&str>,
        deadline_date: Option<&str>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        self.set_start_date(start_date, now_iso)?;
        let current_due = read_task_due(&self.doc)?;
        match due_date {
            Some(d) => {
                let updated = match current_due {
                    Some(mut existing) => {
                        existing.date = d.to_string();
                        existing
                    }
                    None => TaskDue {
                        date: d.to_string(),
                        datetime: None,
                        timezone: None,
                        string: None,
                        lang: None,
                        is_recurring: false,
                    },
                };
                self.set_due(Some(&updated), now_iso)?;
            }
            None => {
                self.set_due(None, now_iso)?;
            }
        }

        let current_dl = read_task_deadline(&self.doc)?;
        match deadline_date {
            Some(dl) => {
                let updated = match current_dl {
                    Some(mut existing) => {
                        existing.date = dl.to_string();
                        existing
                    }
                    None => TaskDeadline {
                        date: dl.to_string(),
                        lang: None,
                    },
                };
                self.set_deadline(Some(&updated), now_iso)?;
            }
            None => {
                self.set_deadline(None, now_iso)?;
            }
        }
        Ok(())
    }

    pub fn set_recurrence_id(
        &mut self,
        recurrence_id: Option<Uuid>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        put_optional_uuid(&mut self.doc, &ROOT, "recurrence_id", recurrence_id)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_url(&mut self, url: Option<&str>, now_iso: &str) -> Result<(), CoreError> {
        put_optional_str(&mut self.doc, &ROOT, "url", url)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Add-wins OR-Set addition: inserts `tags[tag_id] = <unique_addition_uuid>`.
    pub fn add_tag(&mut self, tag_id: Uuid, now_iso: &str) -> Result<(), CoreError> {
        let tags_obj = get_obj_id(&self.doc, &ROOT, "tags")?;
        self.doc
            .put(&tags_obj, tag_id.to_string(), Uuid::new_v4().to_string())?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Add-wins OR-Set removal: deletes the `tag_id` key from `tags` (rather than writing `false`),
    /// so a concurrent `add_tag` on another replica always wins over `remove_tag`.
    pub fn remove_tag(&mut self, tag_id: Uuid, now_iso: &str) -> Result<(), CoreError> {
        let tags_obj = get_obj_id(&self.doc, &ROOT, "tags")?;
        self.doc.delete(&tags_obj, tag_id.to_string())?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Add-wins OR-Set addition for string `labels`.
    pub fn add_label(&mut self, label: &str, now_iso: &str) -> Result<(), CoreError> {
        let labels_obj = ensure_map_obj(&mut self.doc, &ROOT, "labels")?;
        self.doc
            .put(&labels_obj, label, Uuid::new_v4().to_string())?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    /// Add-wins OR-Set removal for string `labels`.
    pub fn remove_label(&mut self, label: &str, now_iso: &str) -> Result<(), CoreError> {
        if let Ok(labels_obj) = get_obj_id(&self.doc, &ROOT, "labels") {
            self.doc.delete(&labels_obj, label)?;
            self.doc.put(ROOT, "updated_at", now_iso)?;
        }
        Ok(())
    }

    pub fn add_assignee(&mut self, user_id: Uuid, now_iso: &str) -> Result<(), CoreError> {
        let assignees_obj = get_obj_id(&self.doc, &ROOT, "assignees")?;
        self.doc.put(
            &assignees_obj,
            user_id.to_string(),
            Uuid::new_v4().to_string(),
        )?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn remove_assignee(&mut self, user_id: Uuid, now_iso: &str) -> Result<(), CoreError> {
        let assignees_obj = get_obj_id(&self.doc, &ROOT, "assignees")?;
        self.doc.delete(&assignees_obj, user_id.to_string())?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_custom_field(
        &mut self,
        key: &str,
        val_json: &str,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        let cf_obj = get_obj_id(&self.doc, &ROOT, "custom_fields")?;
        self.doc.put(&cf_obj, key, val_json)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }

    pub fn set_foreign_sync_id(
        &mut self,
        service: &str,
        value: &serde_json::Value,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        let f_obj = ensure_map_obj(&mut self.doc, &ROOT, "foreign_sync_ids")?;
        let json_str = serde_json::to_string(value)
            .map_err(|e| CoreError::SchemaError(format!("Invalid foreign_sync_id JSON: {e}")))?;
        self.doc.put(&f_obj, service, json_str)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }

    pub fn remove_foreign_sync_id(
        &mut self,
        service: &str,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        if let Ok(f_obj) = get_obj_id(&self.doc, &ROOT, "foreign_sync_ids") {
            self.doc.delete(&f_obj, service)?;
            self.doc.put(ROOT, "updated_at", now_iso)?;
        }
        Ok(())
    }



    /// Delete-wins soft deletion: inserts a unique `DeletionRecord` into `deletions`.
    /// Concurrent property edits or restores of *older* deletions will not resurrect the task.
    pub fn delete_task(
        &mut self,
        deleted_by: Uuid,
        reason: Option<&str>,
        now_iso: &str,
    ) -> Result<Uuid, CoreError> {
        let deletion_id = Uuid::new_v4();
        let deletions_obj = get_obj_id(&self.doc, &ROOT, "deletions")?;
        let entry = self
            .doc
            .put_object(&deletions_obj, deletion_id.to_string(), ObjType::Map)?;
        self.doc
            .put(&entry, "deletion_id", deletion_id.to_string())?;
        self.doc.put(&entry, "deleted_by", deleted_by.to_string())?;
        self.doc.put(&entry, "deleted_at", now_iso)?;
        put_optional_str(&mut self.doc, &entry, "reason", reason)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(deletion_id)
    }

    /// Restores a deleted task by deleting all currently observed keys in `deletions`.
    /// If another replica concurrently calls `delete_task`, its new key survives.
    pub fn restore_task(&mut self, now_iso: &str) -> Result<(), CoreError> {
        let deletions_obj = get_obj_id(&self.doc, &ROOT, "deletions")?;
        let keys: Vec<String> = self.doc.keys(&deletions_obj).collect();
        for k in keys {
            self.doc.delete(&deletions_obj, k)?;
        }
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn state(&self) -> Result<TaskState, CoreError> {
        let schema_version = get_u64(&self.doc, &ROOT, "schema_version")?.unwrap_or(1);
        let id = get_required_uuid(&self.doc, &ROOT, "id")?;
        let workspace_id = get_required_uuid(&self.doc, &ROOT, "workspace_id")?;
        let project_id = get_optional_uuid(&self.doc, &ROOT, "project_id")?;
        let section_id = get_optional_uuid(&self.doc, &ROOT, "section_id")?;
        let parent_task_id = get_optional_uuid(&self.doc, &ROOT, "parent_task_id")?;
        let title = get_string(&self.doc, &ROOT, "title")?.unwrap_or_default();

        let desc_obj = get_obj_id(&self.doc, &ROOT, "description")?;
        let description = self.doc.text(&desc_obj)?;

        let status = TaskStatus::parse(&get_string(&self.doc, &ROOT, "status")?.unwrap_or_default());
        let is_completed = get_bool(&self.doc, &ROOT, "is_completed")?
            .unwrap_or(status == TaskStatus::Done);
        let priority = get_i64(&self.doc, &ROOT, "priority")?.map(|v| v as i16);
        let sort_key = get_string(&self.doc, &ROOT, "sort_key")?.unwrap_or_else(|| "V".into());
        let day_order = get_i64(&self.doc, &ROOT, "day_order")?.map(|v| v as i32);
        let is_collapsed = get_bool(&self.doc, &ROOT, "is_collapsed")?.unwrap_or(false);

        let creator_id = get_optional_uuid(&self.doc, &ROOT, "creator_id")?;
        let assignee_id = get_optional_uuid(&self.doc, &ROOT, "assignee_id")?;
        let assigner_id = get_optional_uuid(&self.doc, &ROOT, "assigner_id")?;
        let completed_by_id = get_optional_uuid(&self.doc, &ROOT, "completed_by_id")?;

        let start_date = get_string(&self.doc, &ROOT, "start_date")?;
        let due = read_task_due(&self.doc)?;
        let deadline = read_task_deadline(&self.doc)?;
        let duration = read_task_duration(&self.doc)?;
        let completed_at = get_string(&self.doc, &ROOT, "completed_at")?;

        let tags = read_uuid_orset(&self.doc, "tags")?;
        let labels = read_string_orset(&self.doc, "labels")?;
        let assignees = read_uuid_orset(&self.doc, "assignees")?;
        let custom_fields = read_string_map(&self.doc, "custom_fields")?;
        let foreign_sync_ids = read_foreign_sync_ids(&self.doc)?;
        let recurrence_id = get_optional_uuid(&self.doc, &ROOT, "recurrence_id")?;
        let url = get_string(&self.doc, &ROOT, "url")?;
        let deletions = read_deletions_map(&self.doc)?;

        let created_at = get_string(&self.doc, &ROOT, "created_at")?.unwrap_or_default();
        let updated_at = get_string(&self.doc, &ROOT, "updated_at")?.unwrap_or_default();

        Ok(TaskState {
            schema_version,
            id,
            workspace_id,
            project_id,
            section_id,
            parent_task_id,
            title,
            description,
            status,
            is_completed,
            priority,
            sort_key,
            day_order,
            is_collapsed,
            creator_id,
            assignee_id,
            assigner_id,
            completed_by_id,
            start_date,
            due,
            deadline,
            duration,
            completed_at,
            tags,
            labels,
            assignees,
            custom_fields,
            foreign_sync_ids,
            recurrence_id,
            url,
            deletions,
            created_at,
            updated_at,
        })
    }
}

