use std::collections::{BTreeMap, BTreeSet};

use automerge::{transaction::Transactable, AutoCommit, ObjType, ReadDoc, ScalarValue, ROOT};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::automerge::*;
use super::types::*;
use crate::{hierarchy::ProjectHierarchyNode, CoreError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectState {
    pub schema_version: u64,
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub parent_project_id: Option<Uuid>,
    pub parent_write_version: String,

    pub name: String,
    pub description: String,

    pub status: ProjectStatus,
    pub priority: Option<i16>,
    pub sort_key: String,

    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub deadline: Option<String>,

    pub tags: BTreeSet<Uuid>,
    pub custom_fields: BTreeMap<String, String>,
    pub foreign_sync_ids: BTreeMap<String, serde_json::Value>,

    pub deletions: BTreeMap<Uuid, DeletionRecord>,
    pub created_at: String,
    pub updated_at: String,
}

impl ProjectState {
    pub fn is_deleted(&self) -> bool {
        !self.deletions.is_empty()
    }

    pub fn to_hierarchy_node(&self) -> ProjectHierarchyNode {
        ProjectHierarchyNode {
            id: self.id,
            raw_parent_id: self.parent_project_id,
            parent_write_version: self.parent_write_version.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProjectDocument {
    doc: AutoCommit,
}

impl ProjectDocument {
    pub fn new(
        id: Uuid,
        workspace_id: Uuid,
        name: &str,
        description: &str,
        parent_project_id: Option<Uuid>,
        sort_key: &str,
        now_iso: &str,
    ) -> Result<Self, CoreError> {
        let mut doc = AutoCommit::new();
        doc.put(ROOT, "schema_version", CURRENT_SCHEMA_VERSION)?;
        doc.put(ROOT, "entity_type", EntityType::Project.as_str())?;
        doc.put(ROOT, "id", id.to_string())?;
        doc.put(ROOT, "workspace_id", workspace_id.to_string())?;
        put_optional_uuid(&mut doc, &ROOT, "parent_project_id", parent_project_id)?;
        doc.put(ROOT, "name", name)?;

        let desc_obj = doc.put_object(ROOT, "description", ObjType::Text)?;
        doc.splice_text(&desc_obj, 0, 0, description)?;

        doc.put(ROOT, "status", ProjectStatus::Active.as_str())?;
        doc.put(ROOT, "priority", ScalarValue::Null)?;
        doc.put(ROOT, "sort_key", sort_key)?;
        doc.put(ROOT, "start_date", ScalarValue::Null)?;
        doc.put(ROOT, "due_date", ScalarValue::Null)?;
        doc.put(ROOT, "deadline", ScalarValue::Null)?;

        doc.put_object(ROOT, "tags", ObjType::Map)?;
        doc.put_object(ROOT, "custom_fields", ObjType::Map)?;
        doc.put_object(ROOT, "foreign_sync_ids", ObjType::Map)?;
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

    pub fn set_name(&mut self, name: &str, now_iso: &str) -> Result<(), CoreError> {
        self.doc.put(ROOT, "name", name)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn update_description(&mut self, new_markdown: &str, now_iso: &str) -> Result<(), CoreError> {
        let desc_obj = get_obj_id(&self.doc, &ROOT, "description")?;
        self.doc.update_text(&desc_obj, new_markdown)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_parent_project_id(
        &mut self,
        parent_id: Option<Uuid>,
        now_iso: &str,
    ) -> Result<(), CoreError> {
        put_optional_uuid(&mut self.doc, &ROOT, "parent_project_id", parent_id)?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn set_status(&mut self, status: ProjectStatus, now_iso: &str) -> Result<(), CoreError> {
        self.doc.put(ROOT, "status", status.as_str())?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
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



    pub fn add_tag(&mut self, tag_id: Uuid, now_iso: &str) -> Result<(), CoreError> {
        let tags_obj = get_obj_id(&self.doc, &ROOT, "tags")?;
        self.doc
            .put(&tags_obj, tag_id.to_string(), Uuid::new_v4().to_string())?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn remove_tag(&mut self, tag_id: Uuid, now_iso: &str) -> Result<(), CoreError> {
        let tags_obj = get_obj_id(&self.doc, &ROOT, "tags")?;
        self.doc.delete(&tags_obj, tag_id.to_string())?;
        self.doc.put(ROOT, "updated_at", now_iso)?;
        Ok(())
    }



    pub fn delete_project(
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

    pub fn restore_project(&mut self, now_iso: &str) -> Result<(), CoreError> {
        let deletions_obj = get_obj_id(&self.doc, &ROOT, "deletions")?;
        let keys: Vec<String> = self.doc.keys(&deletions_obj).collect();
        for k in keys {
            self.doc.delete(&deletions_obj, k)?;
        }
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



    pub fn state(&self) -> Result<ProjectState, CoreError> {
        let schema_version = get_u64(&self.doc, &ROOT, "schema_version")?.unwrap_or(1);
        let id = get_required_uuid(&self.doc, &ROOT, "id")?;
        let workspace_id = get_required_uuid(&self.doc, &ROOT, "workspace_id")?;
        let parent_project_id = get_optional_uuid(&self.doc, &ROOT, "parent_project_id")?;

        let parent_write_version = match self.doc.get(ROOT, "parent_project_id")? {
            Some((_, op_id)) => op_id.to_string(),
            None => String::new(),
        };

        let name = get_string(&self.doc, &ROOT, "name")?.unwrap_or_default();
        let desc_obj = get_obj_id(&self.doc, &ROOT, "description")?;
        let description = self.doc.text(&desc_obj)?;

        let status =
            ProjectStatus::parse(&get_string(&self.doc, &ROOT, "status")?.unwrap_or_default());
        let priority = get_i64(&self.doc, &ROOT, "priority")?.map(|v| v as i16);
        let sort_key = get_string(&self.doc, &ROOT, "sort_key")?.unwrap_or_else(|| "V".into());

        let start_date = get_string(&self.doc, &ROOT, "start_date")?;
        let due_date = get_string(&self.doc, &ROOT, "due_date")?;
        let deadline = get_string(&self.doc, &ROOT, "deadline")?;

        let tags = read_uuid_orset(&self.doc, "tags")?;
        let custom_fields = read_string_map(&self.doc, "custom_fields")?;
        let foreign_sync_ids = read_foreign_sync_ids(&self.doc)?;
        let deletions = read_deletions_map(&self.doc)?;

        let created_at = get_string(&self.doc, &ROOT, "created_at")?.unwrap_or_default();
        let updated_at = get_string(&self.doc, &ROOT, "updated_at")?.unwrap_or_default();

        Ok(ProjectState {
            schema_version,
            id,
            workspace_id,
            parent_project_id,
            parent_write_version,
            name,
            description,
            status,
            priority,
            sort_key,
            start_date,
            due_date,
            deadline,
            tags,
            custom_fields,
            foreign_sync_ids,
            deletions,
            created_at,
            updated_at,
        })
    }
}

