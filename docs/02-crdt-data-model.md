# 2. CRDT Data Model & Consistency Rules

## 2.1 Document Granularity

Each independently editable entity is stored as its own Automerge document (`automerge::AutoCommit`). This avoids single-document contention, allows partial workspace loading, and bounds per-document history size.

| Entity Type | Document ID Prefix / UUID | Contents |
| :--- | :--- | :--- |
| `Project` | `UUID` | Project metadata, `parent_project_id`, `sort_key`, tags, custom fields, deletion tokens |
| `Task` | `UUID` | Task metadata, `project_id`, `parent_task_id`, `sort_key`, collaborative `description`, tags, assignees, custom fields, deletion tokens |
| `Tag` | `UUID` | Tag name, color, workspace scope, deletion tokens |
| `Comment` | `UUID` | Target entity (`task_id`), author `user_id`, collaborative `body`, timestamps, deletion tokens |

### Task Document Schema

`TaskDocument` models comprehensive task metadata alongside multi-user CRDT extensions:

```rust
pub struct TaskDue {
    pub date: String,             // YYYY-MM-DD
    pub datetime: Option<String>, // Optional RFC-3339 UTC timestamp
    pub timezone: Option<String>, // Optional IANA timezone (e.g., "America/New_York")
    pub string: Option<String>,   // Human-readable schedule (e.g., "every Monday at 9am")
    pub lang: Option<String>,     // Two-letter language code (e.g., "en")
    pub is_recurring: bool,
}

pub struct TaskDeadline {
    pub date: String,             // Hard cutoff date (YYYY-MM-DD)
    pub lang: Option<String>,     // Two-letter language code (e.g., "en")
}

pub enum DurationUnit {
    Minute,
    Day,
}

pub struct TaskDuration {
    pub amount: u32,              // Positive integer > 0
    pub unit: DurationUnit,       // "minute" or "day"
}

pub struct TaskState {
    pub schema_version: u64,
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub project_id: Option<Uuid>,
    pub section_id: Option<Uuid>,      // Section identifier within a project
    pub parent_task_id: Option<Uuid>,  // Subtask hierarchy parent

    pub title: String,                 // Task title/headline
    pub description: String,           // Stored in Automerge as ObjType::Text for character-level CRDT merge

    pub status: TaskStatus,            // Todo, InProgress, Blocked, Done, Canceled
    pub is_completed: bool,            // Completion flag
    pub priority: Option<i16>,         // Priority level (1=Urgent, 2=High, 3=Medium, 4=Normal)
    pub sort_key: String,              // Lexicographical fractional index
    pub day_order: Option<i32>,        // Daily view ordering index
    pub is_collapsed: bool,            // Subtask collapsed state in UI

    pub creator_id: Option<Uuid>,      // Creator user ID
    pub assignee_id: Option<Uuid>,     // Primary assignee user ID
    pub assigner_id: Option<Uuid>,     // User ID that assigned the task
    pub completed_by_id: Option<Uuid>, // User ID that marked the task complete

    pub start_date: Option<String>,    // ISO-8601 YYYY-MM-DD
    pub due: Option<TaskDue>,          // Structured due object
    pub deadline: Option<TaskDeadline>,// Structured deadline object
    pub duration: Option<TaskDuration>,// Estimated duration ({ amount, unit })
    pub completed_at: Option<String>,  // RFC-3339 timestamp

    pub tags: BTreeSet<Uuid>,          // Stored in Automerge as Map<TagUuid, AdditionUuid>
    pub labels: BTreeSet<String>,      // String labels (Map<LabelName, AdditionUuid>)
    pub assignees: BTreeSet<Uuid>,     // Multi-assignee OR-Set (Map<UserUuid, AdditionUuid>)
    pub custom_fields: BTreeMap<String, String>,

    pub recurrence_id: Option<Uuid>,
    pub url: Option<String>,           // Canonical task URL / external reference link

    pub deletions: BTreeMap<Uuid, DeletionRecord>, // Non-empty => soft-deleted (delete-wins)
    pub created_at: String,
    pub updated_at: String,
}
```

### Project Document Schema

```rust
pub struct ProjectState {
    pub schema_version: u32,
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub parent_project_id: Option<Uuid>,

    pub name: String,
    pub description: String, // Stored in Automerge as ObjType::Text

    pub status: ProjectStatus,
    pub priority: Option<i16>,
    pub sort_key: String,    // Lexicographical fractional index

    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub deadline: Option<String>,

    pub tags: BTreeSet<Uuid>,
    pub custom_fields: BTreeMap<String, serde_json::Value>,

    pub deletions: BTreeMap<Uuid, DeletionRecord>,
    pub created_at: String,
    pub updated_at: String,
}
```

---

## 2.2 Field-Level CRDT Semantics

| Field | Automerge Representation | Concurrent Edit Resolution |
| :--- | :--- | :--- |
| `title`, `status`, `priority`, dates, `sort_key` | Scalar (`ScalarValue::Str`, `Int`, etc.) | Deterministic Automerge LWW/hash winner; conflicting values inspectable via `get_all` |
| `description` | `ObjType::Text` | Character-level CRDT merge (`splice` or Myers diff via `update_text`) |
| `tags`, `assignees` | `ObjType::Map` (`key -> addition_uuid`) | **Add-wins Observed-Remove (OR-Set)**: adding inserts `map[id] = Uuid::new_v4()`; removing executes `delete(map, id)`. Writing a fresh UUID token on every addition ensures Automerge always emits a new causal `Put` operation even if the key was already present before a fork, guaranteeing that concurrent add + remove always preserves the addition. |
| `deletions` | `ObjType::Map` (`deletion_id -> meta`) | **Delete-wins**: deleting inserts a new `deletion_id` entry; restoring deletes all currently observed keys in `deletions`. Entity is deleted iff `len(deletions) > 0`. |
| `custom_fields` | Nested `ObjType::Map` | Per-key independent merge |

---

## 2.3 Collaborative Markdown Editing (`splice` & Diff-to-Splice)

Automerge's `ObjType::Text` merges concurrent insertions and deletions at the character/grapheme level. To support both live editors and whole-string callers:

1. **Incremental Splice API**: `splice_description(pos, del_count, insert_text)` directly invokes `doc.splice_text(...)`.
2. **Whole-String Diff-to-Splice API**: `set_description(new_markdown)` invokes `doc.update_text(&text_obj, new_markdown)`, which computes the minimal diff against the existing `ObjType::Text` and emits only the necessary character-level insertions and deletions.
   - Example: If the initial text is `"Replace the bathroom plumbing."`, User A calls `set_description("Replace the bathroom plumbing and fittings.")`, and User B concurrently calls `set_description("Replace the bathroom plumbing before December.")`, the merged result preserves both additions (`"Replace the bathroom plumbing and fittings before December."` or `"Replace the bathroom plumbing before December and fittings."`).

---

## 2.4 Manual Ordering via Fractional Indexing (`sort_key`)

Rather than storing an array of task IDs inside `ProjectDocument` (which would require multi-document transactions when creating or moving tasks), every `TaskDocument` and `ProjectDocument` owns a lexicographical `sort_key: String`.

- **Base-62 Alphabet**: `"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"`
- **Midpoint Generation**: `fractional_index_between(prev: Option<&str>, next: Option<&str>) -> String` produces a string strictly between `prev` and `next` in ASCII/UTF-8 byte order.
- **Deterministic Tie-Breaking**: SQL queries sort by `ORDER BY sort_key ASC, id ASC`. Even if two offline peers insert two different tasks into the exact same slot concurrently, both tasks retain valid keys and sort deterministically across all replicas.

---

## 2.5 Deterministic Project Hierarchy Cycle Resolution

When two offline users move projects concurrently (e.g., User A sets `X.parent = Y` while User B sets `Y.parent = X`), merging both documents succeeds in Automerge but forms a cycle in the project graph.

NotYetDone resolves cycles **purely in the derived projection layer** without generating corrective CRDT edits (which could cause infinite ping-pong loops between replicas):

1. Collect all non-deleted projects in a workspace and their raw `parent_project_id` + causal revision key `(change_max_op_counter, actor_hash, project_id)`.
2. Trace ancestor chains to detect cycles (`P_1 -> P_2 -> ... -> P_k -> P_1`) and references to missing/deleted parents.
3. For each detected cycle, identify the edge with the **lowest precedence** (the edge with the highest `(op_counter, project_id)` tuple—i.e., the latest conflicting move that closed the loop, broken deterministically by `project_id`).
4. In the SQL projection (`project_index`), suppress that single parent pointer (`effective_parent_id = NULL`, `raw_parent_id = <original>`, `has_cycle_conflict = TRUE`).
5. Expose `has_cycle_conflict` in the SDK and API so the UI can prompt the user to pick a new parent if desired.

---

## 2.6 Schema Evolution

Every document carries `schema_version: u32` (initially `1`).
- Clients and servers preserve unknown fields inside the Automerge map because mutations only modify targeted keys rather than overwriting the root map.
- Forward migrations are idempotent functions (`migrate_v1_to_v2(&mut AutoCommit)`) that only add default optional fields or transform deprecated keys.

---

## 2.7 Recurrence & Deadline Semantics

### In-Place Recurrence Advancement & Completed Instance Archival
When completing a task (`complete_task`), if `due.is_recurring == true`:
1. The next occurrence is calculated via `calculate_next_occurrence` (supporting strict `every` intervals from due date or completion-relative `every!` intervals from completion date).
2. **Archived Completed Snapshot**: Before advancing the active document, an archived completed task document is spawned with `status = TaskStatus::Done`, `is_completed = true`, `completed_at = now`, the original occurrence's `due` (marked `is_recurring = false`) and `deadline`, and associated via the shared `recurrence_id`. This guarantees that completed instances appear in the Completed Tasks list and activity log.
3. The active task remains active in place (`status = TaskStatus::Todo`, `is_completed = false`), advancing `due.date` and `due.datetime`, recording `last_completed_at`, and maintaining the shared `recurrence_id`.
4. If an `until` cutoff date has been reached or passed, the recurring series concludes and the task marks completed as `Done` without spawning further occurrences.

### Deadline Relative Offset Preservation
When a recurring task has both a `due` date and a hard cutoff `deadline`:
- **Relative Difference Preservation**: The relative difference in days between the task's due date and its deadline (`diff_days = deadline_date - due_date`) is strictly maintained for all future recurring instances.
- Upon completion and rescheduling:
  $$\text{next\_deadline} = \text{next\_due} + (\text{orig\_deadline} - \text{orig\_due})$$
  - **Example (+3 days)**: A task due on `2026-11-10` with deadline `2026-11-13` (+3 days) recurring `every week` reschedules to due `2026-11-17` with deadline `2026-11-20` (+3 days).
  - **Same-Day Deadlines (0 days)**: If due date and deadline coincide, both advance in lockstep to the same date on future occurrences.
  - **Negative Offsets**: If a deadline is set prior to the due date, the negative offset is similarly maintained.
- Both the Automerge CRDT state and the SQL read projection (`task_index`) update atomically upon completing the instance.
