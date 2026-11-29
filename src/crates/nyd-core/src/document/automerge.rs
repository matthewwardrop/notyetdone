use std::collections::{BTreeMap, BTreeSet};

use automerge::{transaction::Transactable, AutoCommit, ObjId, ObjType, ReadDoc, ScalarValue, Value, ROOT};
use uuid::Uuid;

use super::types::*;
use crate::CoreError;

pub fn inspect_document_metadata(
    automerge_bytes: &[u8],
) -> Result<(Uuid, Uuid, EntityType), CoreError> {
    let doc = AutoCommit::load(automerge_bytes)?;
    let id = get_required_uuid(&doc, &ROOT, "id")?;
    let workspace_id = get_required_uuid(&doc, &ROOT, "workspace_id")?;
    let entity_type_str = get_string(&doc, &ROOT, "entity_type")?
        .ok_or_else(|| CoreError::SchemaError("missing entity_type".into()))?;
    let entity_type = EntityType::parse(&entity_type_str)?;
    Ok((id, workspace_id, entity_type))
}

pub(super) fn ensure_map_obj(doc: &mut AutoCommit, parent: &ObjId, key: &str) -> Result<ObjId, CoreError> {
    match doc.get(parent, key)? {
        Some((Value::Object(ObjType::Map), id)) => Ok(id),
        _ => Ok(doc.put_object(parent, key, ObjType::Map)?),
    }
}

pub(super) fn read_task_due(doc: &AutoCommit) -> Result<Option<TaskDue>, CoreError> {
    match doc.get(ROOT, "due")? {
        Some((Value::Object(ObjType::Map), due_id)) => {
            let Some(date) = get_string(doc, &due_id, "date")? else {
                return Ok(None);
            };
            let datetime = get_string(doc, &due_id, "datetime")?;
            let timezone = get_string(doc, &due_id, "timezone")?;
            let string = get_string(doc, &due_id, "string")?;
            let lang = get_string(doc, &due_id, "lang")?;
            let is_recurring = get_bool(doc, &due_id, "is_recurring")?.unwrap_or(false);
            Ok(Some(TaskDue {
                date,
                datetime,
                timezone,
                string,
                lang,
                is_recurring,
            }))
        }
        Some((Value::Scalar(s), _)) => match s.as_ref() {
            ScalarValue::Str(date_str) => Ok(Some(TaskDue {
                date: date_str.to_string(),
                datetime: None,
                timezone: None,
                string: None,
                lang: None,
                is_recurring: false,
            })),
            _ => Ok(None),
        },
        _ => {
            // Backward compatibility with legacy `due_date` scalar field
            if let Some(legacy_date) = get_string(doc, &ROOT, "due_date")? {
                Ok(Some(TaskDue {
                    date: legacy_date,
                    datetime: None,
                    timezone: None,
                    string: None,
                    lang: None,
                    is_recurring: false,
                }))
            } else {
                Ok(None)
            }
        }
    }
}

pub(super) fn read_task_deadline(doc: &AutoCommit) -> Result<Option<TaskDeadline>, CoreError> {
    match doc.get(ROOT, "deadline")? {
        Some((Value::Object(ObjType::Map), dl_id)) => {
            let Some(date) = get_string(doc, &dl_id, "date")? else {
                return Ok(None);
            };
            let lang = get_string(doc, &dl_id, "lang")?;
            Ok(Some(TaskDeadline { date, lang }))
        }
        Some((Value::Scalar(s), _)) => match s.as_ref() {
            ScalarValue::Str(date_str) => Ok(Some(TaskDeadline {
                date: date_str.to_string(),
                lang: None,
            })),
            _ => Ok(None),
        },
        _ => Ok(None),
    }
}

pub(super) fn read_task_duration(doc: &AutoCommit) -> Result<Option<TaskDuration>, CoreError> {
    match doc.get(ROOT, "duration")? {
        Some((Value::Object(ObjType::Map), dur_id)) => {
            let Some(amount) = get_u64(doc, &dur_id, "amount")? else {
                return Ok(None);
            };
            let unit_str = get_string(doc, &dur_id, "unit")?.unwrap_or_else(|| "minute".into());
            Ok(Some(TaskDuration {
                amount: amount as u32,
                unit: DurationUnit::parse(&unit_str),
            }))
        }
        _ => Ok(None),
    }
}

pub(super) fn put_optional_uuid(
    doc: &mut AutoCommit,
    obj: &ObjId,
    key: &str,
    val: Option<Uuid>,
) -> Result<(), CoreError> {
    match val {
        Some(u) => doc.put(obj, key, u.to_string())?,
        None => doc.put(obj, key, ScalarValue::Null)?,
    }
    Ok(())
}

pub(super) fn put_optional_str(
    doc: &mut AutoCommit,
    obj: &ObjId,
    key: &str,
    val: Option<&str>,
) -> Result<(), CoreError> {
    match val {
        Some(s) => doc.put(obj, key, s)?,
        None => doc.put(obj, key, ScalarValue::Null)?,
    }
    Ok(())
}

pub(super) fn get_obj_id(doc: &AutoCommit, parent: &ObjId, key: &str) -> Result<ObjId, CoreError> {
    match doc.get(parent, key)? {
        Some((Value::Object(_), id)) => Ok(id),
        _ => Err(CoreError::SchemaError(format!(
            "missing or non-object field: {key}"
        ))),
    }
}

pub(super) fn get_string(doc: &AutoCommit, obj: &ObjId, key: &str) -> Result<Option<String>, CoreError> {
    match doc.get(obj, key)? {
        Some((Value::Scalar(s), _)) => match s.as_ref() {
            ScalarValue::Str(st) => Ok(Some(st.to_string())),
            ScalarValue::Null => Ok(None),
            other => Err(CoreError::SchemaError(format!(
                "expected string for {key}, found {other:?}"
            ))),
        },
        None => Ok(None),
        Some((other, _)) => Err(CoreError::SchemaError(format!(
            "expected scalar for {key}, found {other:?}"
        ))),
    }
}

pub(super) fn get_bool(doc: &AutoCommit, obj: &ObjId, key: &str) -> Result<Option<bool>, CoreError> {
    match doc.get(obj, key)? {
        Some((Value::Scalar(s), _)) => match s.as_ref() {
            ScalarValue::Boolean(b) => Ok(Some(*b)),
            ScalarValue::Null => Ok(None),
            other => Err(CoreError::SchemaError(format!(
                "expected boolean for {key}, found {other:?}"
            ))),
        },
        None => Ok(None),
        _ => Err(CoreError::SchemaError(format!("invalid boolean field {key}"))),
    }
}

pub(super) fn get_u64(doc: &AutoCommit, obj: &ObjId, key: &str) -> Result<Option<u64>, CoreError> {
    match doc.get(obj, key)? {
        Some((Value::Scalar(s), _)) => match s.as_ref() {
            ScalarValue::Uint(v) => Ok(Some(*v)),
            ScalarValue::Int(v) => Ok(Some(*v as u64)),
            ScalarValue::Null => Ok(None),
            other => Err(CoreError::SchemaError(format!(
                "expected uint for {key}, found {other:?}"
            ))),
        },
        None => Ok(None),
        _ => Err(CoreError::SchemaError(format!("invalid uint field {key}"))),
    }
}

pub(super) fn get_i64(doc: &AutoCommit, obj: &ObjId, key: &str) -> Result<Option<i64>, CoreError> {
    match doc.get(obj, key)? {
        Some((Value::Scalar(s), _)) => match s.as_ref() {
            ScalarValue::Int(v) => Ok(Some(*v)),
            ScalarValue::Uint(v) => Ok(Some(*v as i64)),
            ScalarValue::Null => Ok(None),
            other => Err(CoreError::SchemaError(format!(
                "expected int for {key}, found {other:?}"
            ))),
        },
        None => Ok(None),
        _ => Err(CoreError::SchemaError(format!("invalid int field {key}"))),
    }
}

pub(super) fn get_required_uuid(doc: &AutoCommit, obj: &ObjId, key: &str) -> Result<Uuid, CoreError> {
    let s = get_string(doc, obj, key)?
        .ok_or_else(|| CoreError::SchemaError(format!("missing required UUID field: {key}")))?;
    Uuid::parse_str(&s).map_err(|e| CoreError::SchemaError(format!("invalid UUID in {key}: {e}")))
}

pub(super) fn get_optional_uuid(doc: &AutoCommit, obj: &ObjId, key: &str) -> Result<Option<Uuid>, CoreError> {
    match get_string(doc, obj, key)? {
        Some(s) if !s.is_empty() => Ok(Some(Uuid::parse_str(&s).map_err(|e| {
            CoreError::SchemaError(format!("invalid UUID in {key}: {e}"))
        })?)),
        _ => Ok(None),
    }
}

pub(super) fn read_uuid_orset(doc: &AutoCommit, key: &str) -> Result<BTreeSet<Uuid>, CoreError> {
    let obj = get_obj_id(doc, &ROOT, key)?;
    let mut set = BTreeSet::new();
    for k in doc.keys(&obj) {
        if let Ok(u) = Uuid::parse_str(&k) {
            set.insert(u);
        }
    }
    Ok(set)
}

pub(super) fn read_string_orset(doc: &AutoCommit, key: &str) -> Result<BTreeSet<String>, CoreError> {
    let Ok(obj) = get_obj_id(doc, &ROOT, key) else {
        return Ok(BTreeSet::new());
    };
    Ok(doc.keys(&obj).collect())
}

pub(super) fn read_string_map(doc: &AutoCommit, key: &str) -> Result<BTreeMap<String, String>, CoreError> {
    let obj = get_obj_id(doc, &ROOT, key)?;
    let mut map = BTreeMap::new();
    for k in doc.keys(&obj) {
        if let Some(val) = get_string(doc, &obj, &k)? {
            map.insert(k, val);
        }
    }
    Ok(map)
}

pub(super) fn read_deletions_map(doc: &AutoCommit) -> Result<BTreeMap<Uuid, DeletionRecord>, CoreError> {
    let obj = get_obj_id(doc, &ROOT, "deletions")?;
    let mut map = BTreeMap::new();
    for k in doc.keys(&obj) {
        if let Some((Value::Object(ObjType::Map), entry_id)) = doc.get(&obj, &k)? {
            let deletion_id = get_required_uuid(doc, &entry_id, "deletion_id")?;
            let deleted_by = get_required_uuid(doc, &entry_id, "deleted_by")?;
            let deleted_at = get_string(doc, &entry_id, "deleted_at")?.unwrap_or_default();
            let reason = get_string(doc, &entry_id, "reason")?;
            map.insert(
                deletion_id,
                DeletionRecord {
                    deletion_id,
                    deleted_by,
                    deleted_at,
                    reason,
                },
            );
        }
    }
    Ok(map)
}

pub(super) fn read_foreign_sync_ids(
    doc: &AutoCommit,
) -> Result<BTreeMap<String, serde_json::Value>, CoreError> {
    let mut map = BTreeMap::new();
    let obj = match get_obj_id(doc, &ROOT, "foreign_sync_ids") {
        Ok(id) => id,
        Err(_) => return Ok(map),
    };
    for k in doc.keys(&obj) {
        if let Some(val) = get_string(doc, &obj, &k)? {
            let parsed = serde_json::from_str(&val).unwrap_or(serde_json::Value::String(val));
            map.insert(k, parsed);
        }
    }
    Ok(map)
}
