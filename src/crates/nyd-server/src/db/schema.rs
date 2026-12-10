diesel::table! {
    users (id) {
        id -> Text,
        username -> Text,
        display_name -> Text,
        email -> Nullable<Text>,
        password_hash -> Nullable<Text>,
        default_workspace_id -> Text,
        created_at -> Text,
        is_admin -> Integer,
        is_active -> Integer,
    }
}

diesel::table! {
    api_tokens (token_hash) {
        token_hash -> Text,
        token_prefix -> Text,
        user_id -> Text,
        name -> Text,
        created_at -> Text,
        revoked_at -> Nullable<Text>,
    }
}

diesel::table! {
    workspaces (id) {
        id -> Text,
        name -> Text,
        current_seq -> BigInt,
    }
}

diesel::table! {
    workspace_members (workspace_id, user_id) {
        workspace_id -> Text,
        user_id -> Text,
        role -> Text,
    }
}

diesel::table! {
    documents (id) {
        id -> Text,
        workspace_id -> Text,
        entity_type -> Text,
        automerge_bytes -> Binary,
        last_workspace_seq -> BigInt,
    }
}

diesel::table! {
    project_index (id) {
        id -> Text,
        workspace_id -> Text,
        raw_parent_id -> Nullable<Text>,
        effective_parent_id -> Nullable<Text>,
        has_cycle_conflict -> Integer,
        name -> Text,
        description -> Text,
        status -> Text,
        priority -> Nullable<Integer>,
        sort_key -> Text,
        foreign_sync_ids_json -> Text,
        deleted -> Integer,
        last_workspace_seq -> BigInt,
    }
}

diesel::table! {
    task_index (id) {
        id -> Text,
        workspace_id -> Text,
        project_id -> Nullable<Text>,
        section_id -> Nullable<Text>,
        parent_task_id -> Nullable<Text>,
        title -> Text,
        description -> Text,
        status -> Text,
        is_completed -> Integer,
        priority -> Nullable<Integer>,
        sort_key -> Text,
        day_order -> Nullable<Integer>,
        is_collapsed -> Integer,
        creator_id -> Nullable<Text>,
        assignee_id -> Nullable<Text>,
        assigner_id -> Nullable<Text>,
        completed_by_id -> Nullable<Text>,
        start_date -> Nullable<Text>,
        due_date -> Nullable<Text>,
        due_json -> Nullable<Text>,
        recurrence_json -> Nullable<Text>,
        deadline_json -> Nullable<Text>,
        duration_json -> Nullable<Text>,
        completed_at -> Nullable<Text>,
        url -> Nullable<Text>,
        foreign_sync_ids_json -> Text,
        created_at -> Text,
        updated_at -> Text,
        deleted -> Integer,
        last_workspace_seq -> BigInt,
    }
}

diesel::table! {
    task_tags (task_id, tag_id) {
        task_id -> Text,
        tag_id -> Text,
    }
}

diesel::table! {
    task_labels (task_id, label) {
        task_id -> Text,
        label -> Text,
    }
}

diesel::table! {
    task_assignees (task_id, user_id) {
        task_id -> Text,
        user_id -> Text,
    }
}

diesel::table! {
    workspace_labels (workspace_id, name) {
        workspace_id -> Text,
        name -> Text,
        color -> Nullable<Text>,
    }
}

diesel::table! {
    workspace_filters (id) {
        id -> Text,
        workspace_id -> Text,
        name -> Text,
        query -> Text,
        color -> Nullable<Text>,
        sort_key -> Text,
        created_at -> Text,
        updated_at -> Text,
    }
}

diesel::table! {
    server_config (key) {
        key -> Text,
        value -> Text,
    }
}

diesel::table! {
    entity_foreign_ids (workspace_id, entity_type, service, foreign_id) {
        workspace_id -> Text,
        entity_type -> Text,
        service -> Text,
        foreign_id -> Text,
        entity_id -> Text,
        raw_json -> Text,
        updated_at -> Text,
    }
}

diesel::joinable!(api_tokens -> users (user_id));
diesel::joinable!(workspace_members -> workspaces (workspace_id));
diesel::joinable!(workspace_members -> users (user_id));
diesel::joinable!(documents -> workspaces (workspace_id));
diesel::joinable!(workspace_labels -> workspaces (workspace_id));
diesel::joinable!(workspace_filters -> workspaces (workspace_id));

diesel::allow_tables_to_appear_in_same_query!(
    users,
    api_tokens,
    workspaces,
    workspace_members,
    documents,
    project_index,
    task_index,
    task_tags,
    task_labels,
    task_assignees,
    workspace_labels,
    workspace_filters,
    server_config,
    entity_foreign_ids,
);
