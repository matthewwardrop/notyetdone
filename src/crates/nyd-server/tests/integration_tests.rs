use std::sync::{atomic::Ordering, Arc};

use axum::{body::Body, http::{Request, StatusCode}};
use nyd_sdk::{CreateProjectInput, CreateTaskInput, NydClient, TaskFilter, UpdateTaskInput};
use nyd_server::*;
use tower::ServiceExt;
use uuid::Uuid;

    #[test]
    fn test_two_offline_clients_sync_collaborative_markdown_and_rbac_enforcement() {
        let user_owner = Uuid::new_v4();
        let user_editor = Uuid::new_v4();
        let user_viewer = Uuid::new_v4();

        let server = ServerStore::open_in_memory().unwrap();
        let ws_id = server.create_workspace(user_owner, "Acme Product").unwrap();
        server
            .set_member_role(user_owner, ws_id, user_editor, WorkspaceRole::Editor)
            .unwrap();
        server
            .set_member_role(user_owner, ws_id, user_viewer, WorkspaceRole::Viewer)
            .unwrap();

        let client_a = NydClient::open_in_memory(user_owner.to_string()).unwrap();
        let client_b = NydClient::open_in_memory(user_editor.to_string()).unwrap();
        let client_viewer = NydClient::open_in_memory(user_viewer.to_string()).unwrap();

        // User A creates a task offline and syncs to server
        let created = client_a
            .create_task(CreateTaskInput {
                workspace_id: ws_id.to_string(),
                title: "Plumbing work".into(),
                description: "Replace the bathroom plumbing.".into(),
                priority: Some(3),
                ..Default::default()
            })
            .unwrap();

        sync_client_with_server(&client_a, &server, user_owner, ws_id).unwrap();
        sync_client_with_server(&client_b, &server, user_editor, ws_id).unwrap();
        sync_client_with_server(&client_viewer, &server, user_viewer, ws_id).unwrap();

        // Now both User A and User B go offline and edit the same task concurrently!
        // User A edits description ("and fittings") and sets priority = 1
        client_a
            .update_task(UpdateTaskInput {
                workspace_id: ws_id.to_string(),
                task_id: created.id.clone(),
                description: Some("Replace the bathroom plumbing and fittings.".into()),
                priority: Some(1),
                ..Default::default()
            })
            .unwrap();

        // User B concurrently edits description ("before December") and sets status = InProgress
        client_b
            .update_task(UpdateTaskInput {
                workspace_id: ws_id.to_string(),
                task_id: created.id.clone(),
                description: Some("Replace the bathroom plumbing before December.".into()),
                status: Some("InProgress".into()),
                ..Default::default()
            })
            .unwrap();

        // Sync A -> Server, B -> Server, then A <-> Server and Viewer <-> Server
        sync_client_with_server(&client_a, &server, user_owner, ws_id).unwrap();
        sync_client_with_server(&client_b, &server, user_editor, ws_id).unwrap();
        sync_client_with_server(&client_a, &server, user_owner, ws_id).unwrap();
        sync_client_with_server(&client_viewer, &server, user_viewer, ws_id).unwrap();

        let tasks_a = client_a
            .query_tasks(TaskFilter {
                workspace_id: ws_id.to_string(),
                ..Default::default()
            })
            .unwrap();
        let tasks_b = client_b
            .query_tasks(TaskFilter {
                workspace_id: ws_id.to_string(),
                ..Default::default()
            })
            .unwrap();
        let tasks_server = server.list_tasks(user_owner, ws_id).unwrap();
        let tasks_viewer = client_viewer
            .query_tasks(TaskFilter {
                workspace_id: ws_id.to_string(),
                ..Default::default()
            })
            .unwrap();

        assert_eq!(tasks_a, tasks_b);
        assert_eq!(tasks_a, tasks_server);
        assert_eq!(tasks_a, tasks_viewer);

        let converged = &tasks_a[0];
        assert_eq!(converged.priority, Some(1));
        assert_eq!(converged.status, "InProgress");
        assert!(converged.description.contains("and fittings"));
        assert!(converged.description.contains("before December"));

        // Verify that if the Viewer modifies their local replica and tries to sync to the server,
        // the server rejects the mutation!
        client_viewer
            .update_task(UpdateTaskInput {
                workspace_id: ws_id.to_string(),
                task_id: created.id.clone(),
                title: Some("Hacked by viewer".into()),
                ..Default::default()
            })
            .unwrap();

        let err = sync_client_with_server(&client_viewer, &server, user_viewer, ws_id);
        assert!(err.is_err(), "Viewer must not be permitted to push CRDT changes");
        let server_after = server.list_tasks(user_owner, ws_id).unwrap();
        assert_eq!(server_after[0].title, "Plumbing work");
    }

    #[test]
    fn test_concurrent_project_hierarchy_cycle_synced_between_clients_and_server() {
        let user_a = Uuid::new_v4();
        let user_b = Uuid::new_v4();

        let server = ServerStore::open_in_memory().unwrap();
        let ws_id = server.create_workspace(user_a, "Hierarchy WS").unwrap();
        server
            .set_member_role(user_a, ws_id, user_b, WorkspaceRole::Editor)
            .unwrap();

        let client_a = NydClient::open_in_memory(user_a.to_string()).unwrap();
        let client_b = NydClient::open_in_memory(user_b.to_string()).unwrap();

        let p_x = client_a
            .create_project(CreateProjectInput {
                workspace_id: ws_id.to_string(),
                name: "Project X".into(),
                description: "".into(),
                parent_project_id: None,
                ..Default::default()
            })
            .unwrap();
        let p_y = client_a
            .create_project(CreateProjectInput {
                workspace_id: ws_id.to_string(),
                name: "Project Y".into(),
                description: "".into(),
                parent_project_id: None,
                ..Default::default()
            })
            .unwrap();

        sync_client_with_server(&client_a, &server, user_a, ws_id).unwrap();
        sync_client_with_server(&client_b, &server, user_b, ws_id).unwrap();

        // Offline: User A moves Project X under Project Y, while User B moves Project Y under Project X
        client_a
            .update_project(nyd_sdk::UpdateProjectInput {
                workspace_id: ws_id.to_string(),
                project_id: p_x.id.clone(),
                name: None,
                description: None,
                parent_project_id: Some(p_y.id.clone()),
                clear_parent_project: false,
                status: None,
                priority: None,
                sort_key: None,
                ..Default::default()
            })
            .unwrap();

        client_b
            .update_project(nyd_sdk::UpdateProjectInput {
                workspace_id: ws_id.to_string(),
                project_id: p_y.id.clone(),
                name: None,
                description: None,
                parent_project_id: Some(p_x.id.clone()),
                clear_parent_project: false,
                status: None,
                priority: None,
                sort_key: None,
                ..Default::default()
            })
            .unwrap();

        sync_client_with_server(&client_a, &server, user_a, ws_id).unwrap();
        sync_client_with_server(&client_b, &server, user_b, ws_id).unwrap();
        sync_client_with_server(&client_a, &server, user_a, ws_id).unwrap();

        let projs_a = client_a.list_projects(ws_id.to_string(), false).unwrap();
        let projs_b = client_b.list_projects(ws_id.to_string(), false).unwrap();
        let projs_server = server.list_projects(user_a, ws_id).unwrap();

        assert_eq!(projs_a, projs_b);
        assert_eq!(projs_a, projs_server);
        assert_eq!(
            projs_a.iter().filter(|p| p.has_cycle_conflict).count(),
            1,
            "Cycle must be broken identically on Client A, Client B, and Server"
        );
    }

    #[tokio::test]
    async fn test_rest_and_graphql_command_integration_and_sync_to_offline_client() {
        let user_owner = Uuid::new_v4();
        let store = Arc::new(ServerStore::open_in_memory().unwrap());
        let ws_id = store.create_workspace(user_owner, "API Test").unwrap();
        let app_state = AppState::new(store.clone());
        let router = build_router(app_state);

        // 1. Create a task via REST POST /v1/workspaces/:ws_id/tasks
        let create_req = Request::builder()
            .method("POST")
            .uri(format!("/v1/workspaces/{ws_id}/tasks"))
            .header("content-type", "application/json")
            .header("x-user-id", user_owner.to_string())
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "project_id": null,
                    "title": "Created via REST",
                    "description": "Initial description from webhook.",
                    "priority": 2
                }))
                .unwrap(),
            ))
            .unwrap();

        let resp = router.clone().oneshot(create_req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body_bytes = axum::body::to_bytes(resp.into_body(), 1024 * 64)
            .await
            .unwrap();
        let created_task: TaskView = serde_json::from_slice(&body_bytes).unwrap();

        // 2. Sync offline client with server -> receives the REST-created Automerge document!
        let client = NydClient::open_in_memory(user_owner.to_string()).unwrap();
        sync_client_with_server(&client, &store, user_owner, ws_id).unwrap();

        // 3. Offline client edits description while external integration concurrently updates via GraphQL!
        client
            .update_task(UpdateTaskInput {
                workspace_id: ws_id.to_string(),
                task_id: created_task.id.clone(),
                description: Some("Initial description from webhook (edited offline).".into()),
                ..Default::default()
            })
            .unwrap();

        let gql_query = serde_json::json!({
            "query": "mutation($wsId: String!, $taskId: String!, $input: GqlUpdateTaskInput!) { workspace(id: $wsId) { updateTask(id: $taskId, input: $input) { id title description priority } } }",
            "variables": {
                "wsId": ws_id.to_string(),
                "taskId": created_task.id,
                "input": {
                    "description": "Initial Urgent description from webhook.",
                    "priority": 1
                }
            }
        });

        let gql_req = Request::builder()
            .method("POST")
            .uri("/v1/graphql")
            .header("content-type", "application/json")
            .header("x-user-id", user_owner.to_string())
            .body(Body::from(serde_json::to_string(&gql_query).unwrap()))
            .unwrap();

        let gql_resp = router.clone().oneshot(gql_req).await.unwrap();
        assert_eq!(gql_resp.status(), StatusCode::OK);

        // Verify nested query `workspace(id: ...) { task(id: ...) { ... } tasks { nodes { ... } } }`
        let gql_read_query = serde_json::json!({
            "query": "query($wsId: String!, $taskId: String!) { workspace(id: $wsId) { id name task(id: $taskId) { id title description priority workspace { id name } } tasks { totalCount nodes { id title } } } }",
            "variables": {
                "wsId": ws_id.to_string(),
                "taskId": created_task.id
            }
        });
        let gql_read_req = Request::builder()
            .method("POST")
            .uri("/v1/graphql")
            .header("content-type", "application/json")
            .header("x-user-id", user_owner.to_string())
            .body(Body::from(serde_json::to_string(&gql_read_query).unwrap()))
            .unwrap();
        let gql_read_resp = router.oneshot(gql_read_req).await.unwrap();
        assert_eq!(gql_read_resp.status(), StatusCode::OK);
        let read_bytes = axum::body::to_bytes(gql_read_resp.into_body(), 1024 * 64)
            .await
            .unwrap();
        let read_json: serde_json::Value = serde_json::from_slice(&read_bytes).unwrap();
        assert_eq!(read_json["data"]["workspace"]["task"]["id"], created_task.id);
        assert_eq!(
            read_json["data"]["workspace"]["task"]["workspace"]["id"],
            ws_id.to_string()
        );
        assert_eq!(
            read_json["data"]["workspace"]["tasks"]["nodes"][0]["id"],
            created_task.id
        );

        // 4. Sync client <-> server and verify that the GraphQL diff-to-splice edit and offline client edit merged!
        sync_client_with_server(&client, &store, user_owner, ws_id).unwrap();

        let client_tasks = client
            .query_tasks(TaskFilter {
                workspace_id: ws_id.to_string(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(client_tasks.len(), 1);
        assert_eq!(client_tasks[0].priority, Some(1));
        assert!(
            client_tasks[0].description.contains("Urgent"),
            "description should contain GraphQL edit: {}",
            client_tasks[0].description
        );
        assert!(
            client_tasks[0].description.contains("(edited offline)"),
            "description should contain offline client edit: {}",
            client_tasks[0].description
        );
    }

    #[tokio::test]
    async fn test_user_registration_auto_workspace_and_bearer_token_auth() {
        let store = Arc::new(ServerStore::open_in_memory().unwrap());
        let app_state = AppState::new(store);
        let router = build_router(app_state);

        // 1. Register user via POST /v1/users
        let reg_req = Request::builder()
            .method("POST")
            .uri("/v1/users")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "alice",
                    "display_name": "Alice Smith",
                    "email": "alice@example.com",
                    "token_name": "cli-laptop"
                }))
                .unwrap(),
            ))
            .unwrap();

        let reg_resp = router.clone().oneshot(reg_req).await.unwrap();
        assert_eq!(reg_resp.status(), StatusCode::OK);
        let reg_bytes = axum::body::to_bytes(reg_resp.into_body(), 1024 * 64)
            .await
            .unwrap();
        let registered: RegisteredUserResponse = serde_json::from_slice(&reg_bytes).unwrap();

        assert_eq!(registered.user.username, "alice");
        assert_eq!(registered.default_workspace.name, "Alice Smith's Workspace");
        assert!(registered.api_token.starts_with("tdb_"));

        // 2. Call GET /v1/me using `Authorization: Bearer <api_token>`
        let me_req = Request::builder()
            .method("GET")
            .uri("/v1/me")
            .header("authorization", format!("Bearer {}", registered.api_token))
            .body(Body::empty())
            .unwrap();

        let me_resp = router.clone().oneshot(me_req).await.unwrap();
        assert_eq!(me_resp.status(), StatusCode::OK);
        let me_bytes = axum::body::to_bytes(me_resp.into_body(), 1024 * 64)
            .await
            .unwrap();
        let me_json: serde_json::Value = serde_json::from_slice(&me_bytes).unwrap();
        assert_eq!(me_json["user"]["id"], registered.user.id);
        assert_eq!(me_json["workspaces"][0]["id"], registered.default_workspace.id);

        // 3. Verify an invalid bearer token is rejected with 401 Unauthorized
        let bad_req = Request::builder()
            .method("GET")
            .uri("/v1/me")
            .header("authorization", "Bearer tdb_invalid_token_value")
            .body(Body::empty())
            .unwrap();
        let bad_resp = router.oneshot(bad_req).await.unwrap();
        assert_eq!(bad_resp.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_user_signup_and_admin_user_management() {
        let store = Arc::new(ServerStore::open_in_memory().unwrap());
        let app_state = AppState::new(store.clone());
        let router = build_router(app_state);

        // 1. Verify fresh database needs setup (0 users)
        let status_req = Request::builder()
            .method("GET")
            .uri("/v1/auth/status")
            .body(Body::empty())
            .unwrap();
        let status_resp = router.clone().oneshot(status_req).await.unwrap();
        assert_eq!(status_resp.status(), StatusCode::OK);
        let status_bytes = axum::body::to_bytes(status_resp.into_body(), 1024 * 64).await.unwrap();
        let status_json: serde_json::Value = serde_json::from_slice(&status_bytes).unwrap();
        assert_eq!(status_json["needs_setup"], true);
        assert_eq!(status_json["total_users"], 0);

        // 2. Unauthenticated GET /v1/me returns 401 Unauthorized
        let unauth_req = Request::builder()
            .method("GET")
            .uri("/v1/me")
            .body(Body::empty())
            .unwrap();
        let unauth_resp = router.clone().oneshot(unauth_req).await.unwrap();
        assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

        // 3. First user ("alice") signs up -> automatically becomes Admin!
        let signup_alice = Request::builder()
            .method("POST")
            .uri("/v1/auth/signup")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "alice",
                    "password": "alice-password-123",
                    "display_name": "Alice Admin",
                    "email": "alice@example.com"
                }))
                .unwrap(),
            ))
            .unwrap();
        let alice_resp = router.clone().oneshot(signup_alice).await.unwrap();
        assert_eq!(alice_resp.status(), StatusCode::OK);
        let alice_bytes = axum::body::to_bytes(alice_resp.into_body(), 1024 * 64).await.unwrap();
        let registered_alice: RegisteredUserResponse = serde_json::from_slice(&alice_bytes).unwrap();
        assert_eq!(registered_alice.user.username, "alice");
        assert_eq!(registered_alice.user.is_admin, true);

        // 4. Second user ("bob") signs up -> regular user (not admin)
        let signup_bob = Request::builder()
            .method("POST")
            .uri("/v1/auth/signup")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "bob",
                    "password": "bob-password-456",
                    "display_name": "Bob Builder",
                    "email": "bob@example.com"
                }))
                .unwrap(),
            ))
            .unwrap();
        let bob_resp = router.clone().oneshot(signup_bob).await.unwrap();
        assert_eq!(bob_resp.status(), StatusCode::OK);
        let bob_bytes = axum::body::to_bytes(bob_resp.into_body(), 1024 * 64).await.unwrap();
        let registered_bob: RegisteredUserResponse = serde_json::from_slice(&bob_bytes).unwrap();
        assert_eq!(registered_bob.user.username, "bob");
        assert_eq!(registered_bob.user.is_admin, false);

        // 5. Test login via POST /v1/auth/login with password
        let login_req = Request::builder()
            .method("POST")
            .uri("/v1/auth/login")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "alice",
                    "password": "alice-password-123"
                }))
                .unwrap(),
            ))
            .unwrap();
        let login_resp = router.clone().oneshot(login_req).await.unwrap();
        assert_eq!(login_resp.status(), StatusCode::OK);

        // 6. Test wrong password rejected with 401 Unauthorized
        let bad_login = Request::builder()
            .method("POST")
            .uri("/v1/auth/login")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "alice",
                    "password": "wrong-password"
                }))
                .unwrap(),
            ))
            .unwrap();
        let bad_resp = router.clone().oneshot(bad_login).await.unwrap();
        assert_eq!(bad_resp.status(), StatusCode::UNAUTHORIZED);

        // 7. Non-admin bob blocked from GET /v1/admin/users -> 403 Forbidden
        let bob_admin_req = Request::builder()
            .method("GET")
            .uri("/v1/admin/users")
            .header("authorization", format!("Bearer {}", registered_bob.api_token))
            .body(Body::empty())
            .unwrap();
        let bob_admin_resp = router.clone().oneshot(bob_admin_req).await.unwrap();
        assert_eq!(bob_admin_resp.status(), StatusCode::FORBIDDEN);

        // 8. Admin alice accesses GET /v1/admin/users -> returns alice (admin) and bob (member)
        let admin_list_req = Request::builder()
            .method("GET")
            .uri("/v1/admin/users")
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .body(Body::empty())
            .unwrap();
        let admin_list_resp = router.clone().oneshot(admin_list_req).await.unwrap();
        assert_eq!(admin_list_resp.status(), StatusCode::OK);
        let list_bytes = axum::body::to_bytes(admin_list_resp.into_body(), 1024 * 64).await.unwrap();
        let users: Vec<AdminUserView> = serde_json::from_slice(&list_bytes).unwrap();
        assert_eq!(users.len(), 2);
        assert!(users.iter().any(|u| u.username == "alice" && u.is_admin));
        assert!(users.iter().any(|u| u.username == "bob" && !u.is_admin));

        // 9. Admin creates user "charlie" via POST /v1/admin/users
        let admin_create_req = Request::builder()
            .method("POST")
            .uri("/v1/admin/users")
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "charlie",
                    "display_name": "Charlie Chaplin",
                    "email": "charlie@example.com",
                    "is_admin": false,
                    "token_name": "charlie-token"
                }))
                .unwrap(),
            ))
            .unwrap();
        let admin_create_resp = router.clone().oneshot(admin_create_req).await.unwrap();
        assert_eq!(admin_create_resp.status(), StatusCode::OK);
        let charlie_bytes = axum::body::to_bytes(admin_create_resp.into_body(), 1024 * 64).await.unwrap();
        let charlie: RegisteredUserResponse = serde_json::from_slice(&charlie_bytes).unwrap();
        assert_eq!(charlie.user.username, "charlie");
        assert_eq!(charlie.user.is_admin, false);

        // 10. Admin promotes bob to admin via PATCH /v1/admin/users/:bob_id
        let promote_bob_req = Request::builder()
            .method("PATCH")
            .uri(format!("/v1/admin/users/{}", registered_bob.user.id))
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "is_admin": true,
                    "display_name": "Bob (Administrator)"
                }))
                .unwrap(),
            ))
            .unwrap();
        let promote_resp = router.clone().oneshot(promote_bob_req).await.unwrap();
        assert_eq!(promote_resp.status(), StatusCode::OK);
        let promoted_bob: AdminUserView = serde_json::from_slice(
            &axum::body::to_bytes(promote_resp.into_body(), 1024 * 64).await.unwrap(),
        )
        .unwrap();
        assert_eq!(promoted_bob.is_admin, true);
        assert_eq!(promoted_bob.display_name, "Bob (Administrator)");

        // 11. Bob can now access GET /v1/admin/users
        let bob_admin_req2 = Request::builder()
            .method("GET")
            .uri("/v1/admin/users")
            .header("authorization", format!("Bearer {}", registered_bob.api_token))
            .body(Body::empty())
            .unwrap();
        let bob_admin_resp2 = router.clone().oneshot(bob_admin_req2).await.unwrap();
        assert_eq!(bob_admin_resp2.status(), StatusCode::OK);

        // 12. Admin issues a new token for charlie via POST /v1/admin/users/:id/tokens
        let token_req = Request::builder()
            .method("POST")
            .uri(format!("/v1/admin/users/{}/tokens", charlie.user.id))
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "name": "backup-token"
                }))
                .unwrap(),
            ))
            .unwrap();
        let token_resp = router.clone().oneshot(token_req).await.unwrap();
        assert_eq!(token_resp.status(), StatusCode::OK);
        let new_tok: CreatedApiToken = serde_json::from_slice(
            &axum::body::to_bytes(token_resp.into_body(), 1024 * 64).await.unwrap(),
        )
        .unwrap();
        assert!(new_tok.api_token.starts_with("tdb_"));

        // 13. Admin deactivates charlie via PATCH /v1/admin/users/:id
        let deactivate_req = Request::builder()
            .method("PATCH")
            .uri(format!("/v1/admin/users/{}", charlie.user.id))
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "is_active": false
                }))
                .unwrap(),
            ))
            .unwrap();
        let deactivate_resp = router.clone().oneshot(deactivate_req).await.unwrap();
        assert_eq!(deactivate_resp.status(), StatusCode::OK);

        // 14. Charlie's token is now rejected with 401 Unauthorized
        let charlie_me_req = Request::builder()
            .method("GET")
            .uri("/v1/me")
            .header("authorization", format!("Bearer {}", charlie.api_token))
            .body(Body::empty())
            .unwrap();
        let charlie_me_resp = router.clone().oneshot(charlie_me_req).await.unwrap();
        assert_eq!(charlie_me_resp.status(), StatusCode::UNAUTHORIZED);

        // 15. Admin deletes charlie via DELETE /v1/admin/users/:id
        let del_req = Request::builder()
            .method("DELETE")
            .uri(format!("/v1/admin/users/{}", charlie.user.id))
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .body(Body::empty())
            .unwrap();
        let del_resp = router.clone().oneshot(del_req).await.unwrap();
        assert_eq!(del_resp.status(), StatusCode::OK);

        // Verify charlie is gone
        let alice_uid = Uuid::parse_str(&registered_alice.user.id).unwrap();
        let users_after_del = store.list_all_users(alice_uid).unwrap();
        assert!(!users_after_del.iter().any(|u| u.id == charlie.user.id));

        // 16. Test self-password change via POST /v1/me/password
        let change_pwd_req = Request::builder()
            .method("POST")
            .uri("/v1/me/password")
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "current_password": "alice-password-123",
                    "new_password": "alice-new-password-456"
                }))
                .unwrap(),
            ))
            .unwrap();
        let change_pwd_resp = router.clone().oneshot(change_pwd_req).await.unwrap();
        assert_eq!(change_pwd_resp.status(), StatusCode::OK);

        // Verify login works with new password
        let new_pwd_login = Request::builder()
            .method("POST")
            .uri("/v1/auth/login")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "alice",
                    "password": "alice-new-password-456"
                }))
                .unwrap(),
            ))
            .unwrap();
        let new_pwd_resp = router.clone().oneshot(new_pwd_login).await.unwrap();
        assert_eq!(new_pwd_resp.status(), StatusCode::OK);

        // 17. Test admin resetting a user's password via POST /v1/admin/users/:id/password
        let admin_reset_req = Request::builder()
            .method("POST")
            .uri(format!("/v1/admin/users/{}/password", registered_bob.user.id))
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "password": "bob-reset-by-admin-789"
                }))
                .unwrap(),
            ))
            .unwrap();
        let admin_reset_resp = router.clone().oneshot(admin_reset_req).await.unwrap();
        assert_eq!(admin_reset_resp.status(), StatusCode::OK);

        // Verify bob can login with new admin-set password
        let bob_login = Request::builder()
            .method("POST")
            .uri("/v1/auth/login")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "bob",
                    "password": "bob-reset-by-admin-789"
                }))
                .unwrap(),
            ))
            .unwrap();
        let bob_resp = router.clone().oneshot(bob_login).await.unwrap();
        assert_eq!(bob_resp.status(), StatusCode::OK);

        // 18. Cannot demote or deactivate the only admin
        // Demote bob first
        store.admin_update_user(alice_uid, Uuid::parse_str(&registered_bob.user.id).unwrap(), None, None, Some(false), None, None).unwrap();
        // Now try demoting alice (the only active admin left) -> should fail
        let demote_last_admin = store.admin_update_user(alice_uid, alice_uid, None, None, Some(false), None, None);
        assert!(demote_last_admin.is_err());

        // 19. Test server config: disabling user self-registration
        // Admin gets config
        let cfg_req = Request::builder()
            .method("GET")
            .uri("/v1/admin/config")
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .body(Body::empty())
            .unwrap();
        let cfg_resp = router.clone().oneshot(cfg_req).await.unwrap();
        assert_eq!(cfg_resp.status(), StatusCode::OK);
        let cfg_bytes = axum::body::to_bytes(cfg_resp.into_body(), 1024 * 64).await.unwrap();
        let cfg: ServerConfigView = serde_json::from_slice(&cfg_bytes).unwrap();
        assert_eq!(cfg.allow_registration, true);

        // Admin disables registration
        let update_cfg_req = Request::builder()
            .method("PATCH")
            .uri("/v1/admin/config")
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "allow_registration": false
                }))
                .unwrap(),
            ))
            .unwrap();
        let update_cfg_resp = router.clone().oneshot(update_cfg_req).await.unwrap();
        assert_eq!(update_cfg_resp.status(), StatusCode::OK);

        // Public signup should now fail with 403 Forbidden
        let blocked_signup = Request::builder()
            .method("POST")
            .uri("/v1/auth/signup")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "blockeduser",
                    "password": "blockedpassword123"
                }))
                .unwrap(),
            ))
            .unwrap();
        let blocked_resp = router.clone().oneshot(blocked_signup).await.unwrap();
        assert_eq!(blocked_resp.status(), StatusCode::FORBIDDEN);

        // Admin can still create users
        let admin_create_allowed = Request::builder()
            .method("POST")
            .uri("/v1/admin/users")
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "david",
                    "password": "davidpassword123"
                }))
                .unwrap(),
            ))
            .unwrap();
        let admin_create_resp = router.clone().oneshot(admin_create_allowed).await.unwrap();
        assert_eq!(admin_create_resp.status(), StatusCode::OK);

        // Admin re-enables registration
        let enable_cfg_req = Request::builder()
            .method("PATCH")
            .uri("/v1/admin/config")
            .header("authorization", format!("Bearer {}", registered_alice.api_token))
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "allow_registration": true
                }))
                .unwrap(),
            ))
            .unwrap();
        let enable_cfg_resp = router.clone().oneshot(enable_cfg_req).await.unwrap();
        assert_eq!(enable_cfg_resp.status(), StatusCode::OK);

        // Signup works again
        let unblocked_signup = Request::builder()
            .method("POST")
            .uri("/v1/auth/signup")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_string(&serde_json::json!({
                    "username": "eva",
                    "password": "evapassword123"
                }))
                .unwrap(),
            ))
            .unwrap();
        let unblocked_resp = router.clone().oneshot(unblocked_signup).await.unwrap();
        assert_eq!(unblocked_resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_graphql_graph_dataloaders_pagination_roles_and_graphiql() {
        let store = Arc::new(ServerStore::open_in_memory().unwrap());
        let alice = store
            .register_user("alice", "Alice", Some("alice@example.com"), Some("init"))
            .unwrap();
        let bob = store
            .register_user("bob", "Bob", Some("bob@example.com"), Some("init"))
            .unwrap();
        let charlie = store
            .register_user(
                "charlie",
                "Charlie",
                Some("charlie@example.com"),
                Some("init"),
            )
            .unwrap();
        let alice_id = Uuid::parse_str(&alice.user.id).unwrap();
        let bob_id = Uuid::parse_str(&bob.user.id).unwrap();
        let charlie_id = Uuid::parse_str(&charlie.user.id).unwrap();
        let ws_id = Uuid::parse_str(&alice.default_workspace.id).unwrap();

        let state_disabled = AppState::with_graphiql(store.clone(), false);
        let router_disabled = build_router(state_disabled);
        let giql_off = router_disabled
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/graphiql")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(giql_off.status(), StatusCode::NOT_FOUND);

        let state = AppState::with_graphiql(store.clone(), true);
        let router = build_router(state.clone());
        let giql_on = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/graphiql")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(giql_on.status(), StatusCode::OK);

        // Test `me { createApiToken }`, `addUser(..., role: admin)`, `updateUser(..., role: editor)`,
        // `createProject`, `updateProject`, and `createTask` (with parent & project & assignee).
        let setup_mutation = r#"
            mutation(
                $wsId: String!,
                $bobId: String!
            ) {
                me {
                    createApiToken(name: "ci-runner") {
                        apiToken
                        tokenPrefix
                        name
                    }
                }
                workspace(id: $wsId) {
                    added: addUser(userId: $bobId, role: admin) {
                        role
                        user { id username }
                        workspace { id name }
                    }
                    updatedRole: updateUser(userId: $bobId, role: editor) {
                        role
                        user { id username }
                    }
                    rootProj: createProject(name: "Platform", description: "Root") {
                        id
                        name
                    }
                }
            }
        "#;
        let stats1 = Arc::new(LoaderStats::default());
        let loaders1 = GraphQlLoaders::new(store.clone(), alice_id, stats1);
        let res1 = state
            .graphql_schema
            .execute(
                async_graphql::Request::new(setup_mutation)
                    .variables(async_graphql::Variables::from_json(serde_json::json!({
                        "wsId": ws_id.to_string(),
                        "bobId": bob_id.to_string(),
                    })))
                    .data(alice_id)
                    .data(loaders1),
            )
            .await;
        assert!(res1.errors.is_empty(), "errors: {:?}", res1.errors);
        let data1 = res1.data.into_json().unwrap();
        assert!(data1["me"]["createApiToken"]["apiToken"]
            .as_str()
            .unwrap()
            .starts_with("tdb_"));
        assert_eq!(data1["workspace"]["added"]["role"], "admin");
        assert_eq!(data1["workspace"]["updatedRole"]["role"], "editor");
        let root_proj_id = data1["workspace"]["rootProj"]["id"]
            .as_str()
            .unwrap()
            .to_string();

        // Create child project & update it, plus 3 tasks (1 parent + 2 subtasks) assigned to bob
        let child_proj = store
            .command_create_project(alice_id, ws_id, "API Subproject", "Initial", None)
            .unwrap();
        let update_proj_mutation = r#"
            mutation($wsId: String!, $projId: String!, $parentId: String!, $bobId: String!) {
                workspace(id: $wsId) {
                    updateProject(id: $projId, input: {
                        name: "GraphQL Layer"
                        parentId: $parentId
                        priority: 1
                    }) {
                        id
                        name
                        priority
                        parent { id name }
                    }
                    t1: createTask(input: {
                        projectId: $projId
                        assigneeId: $bobId
                        title: "Parent Task"
                        priority: 1
                    }) { id title }
                }
            }
        "#;
        let stats2 = Arc::new(LoaderStats::default());
        let loaders2 = GraphQlLoaders::new(store.clone(), alice_id, stats2);
        let res2 = state
            .graphql_schema
            .execute(
                async_graphql::Request::new(update_proj_mutation)
                    .variables(async_graphql::Variables::from_json(serde_json::json!({
                        "wsId": ws_id.to_string(),
                        "projId": child_proj.id,
                        "parentId": root_proj_id,
                        "bobId": bob_id.to_string(),
                    })))
                    .data(alice_id)
                    .data(loaders2),
            )
            .await;
        assert!(res2.errors.is_empty(), "errors: {:?}", res2.errors);
        let data2 = res2.data.into_json().unwrap();
        assert_eq!(
            data2["workspace"]["updateProject"]["parent"]["id"],
            root_proj_id
        );
        let parent_task_id = Uuid::parse_str(
            data2["workspace"]["t1"]["id"].as_str().unwrap(),
        )
        .unwrap();
        let child_proj_uuid = Uuid::parse_str(&child_proj.id).unwrap();

        store
            .command_create_task_full(
                alice_id,
                ws_id,
                Some(child_proj_uuid),
                Some(parent_task_id),
                Some(bob_id),
                "Subtask 1",
                "First subtask",
                Some(2),
            )
            .unwrap();
        store
            .command_create_task_full(
                alice_id,
                ws_id,
                Some(child_proj_uuid),
                Some(parent_task_id),
                Some(bob_id),
                "Subtask 2",
                "Second subtask",
                Some(3),
            )
            .unwrap();

        // Execute a deep graph query traversing user(id), workspace(id), members, projects,
        // parent/children projects, tasks, parent/subtasks, creator/assignee/assignees,
        // and verify via `LoaderStats` that DataLoaders deduplicate lookups so each entity
        // is looked up at most once!
        let deep_query = r#"
            query($wsId: String!, $bobId: String!, $charlieId: String!) {
                me {
                    id
                    username
                    email
                    defaultWorkspace { id name }
                    apiTokens { tokenPrefix name }
                }
                user(id: $bobId) {
                    id
                    username
                    displayName
                }
                unrelatedUser: user(id: $charlieId) {
                    id
                    username
                }
                workspace(id: $wsId) {
                    id
                    name
                    role
                    members {
                        role
                        user { id username displayName }
                        workspace { id name }
                    }
                    projects(first: 10) {
                        totalCount
                        pageInfo { hasNextPage endCursor }
                        nodes {
                            id
                            name
                            workspace { id name }
                            parent { id name }
                            children { totalCount nodes { id name } }
                        }
                    }
                    tasks(first: 2) {
                        totalCount
                        pageInfo { hasNextPage endCursor }
                        nodes {
                            id
                            title
                            workspace { id name }
                            project { id name parent { id name } }
                            parent { id title creator { id username } }
                            subtasks { totalCount nodes { id title } }
                            creator { id username displayName }
                            assignee { id username displayName }
                            assignees { id username }
                        }
                    }
                }
            }
        "#;
        let stats3 = Arc::new(LoaderStats::default());
        let loaders3 = GraphQlLoaders::new(store.clone(), alice_id, stats3.clone());
        let res3 = state
            .graphql_schema
            .execute(
                async_graphql::Request::new(deep_query)
                    .variables(async_graphql::Variables::from_json(serde_json::json!({
                        "wsId": ws_id.to_string(),
                        "bobId": bob_id.to_string(),
                        "charlieId": charlie_id.to_string(),
                    })))
                    .data(alice_id)
                    .data(loaders3),
            )
            .await;
        assert!(res3.errors.is_empty(), "errors: {:?}", res3.errors);
        let data3 = res3.data.into_json().unwrap();

        assert_eq!(data3["me"]["username"], "alice");
        assert_eq!(data3["me"]["email"], "alice@example.com");
        assert_eq!(data3["me"]["apiTokens"].as_array().unwrap().len(), 2);
        assert_eq!(data3["user"]["username"], "bob");
        assert!(
            data3["unrelatedUser"].is_null(),
            "unrelated user outside shared workspaces must not be leaked"
        );
        assert_eq!(data3["workspace"]["role"], "owner");
        assert_eq!(data3["workspace"]["members"].as_array().unwrap().len(), 2);
        assert_eq!(data3["workspace"]["projects"]["totalCount"], 2);
        assert_eq!(data3["workspace"]["tasks"]["totalCount"], 3);
        assert_eq!(
            data3["workspace"]["tasks"]["nodes"].as_array().unwrap().len(),
            2
        );
        assert_eq!(data3["workspace"]["tasks"]["pageInfo"]["hasNextPage"], true);

        // Verify DataLoader deduplication:
        // - Only 3 user IDs were queried (alice, bob, charlie), so `user_lookups <= 3` despite being referenced
        //   across `user(id)`, `members.user`, `task.creator`, `task.assignee`, and `task.assignees`!
        assert!(
            stats3.user_lookups.load(Ordering::SeqCst) <= 3,
            "expected at most 3 user lookups, got {}",
            stats3.user_lookups.load(Ordering::SeqCst)
        );
        assert_eq!(
            stats3.project_lookups.load(Ordering::SeqCst),
            0,
            "expected 0 extra project lookups after priming"
        );
        assert_eq!(
            stats3.task_lookups.load(Ordering::SeqCst),
            0,
            "expected 0 extra task lookups after priming"
        );
        assert_eq!(
            stats3.workspace_tasks_lookups.load(Ordering::SeqCst),
            1,
            "workspace tasks must be queried at most once"
        );
        assert_eq!(
            stats3.workspace_projects_lookups.load(Ordering::SeqCst),
            1,
            "workspace projects must be queried at most once"
        );
    }

    #[tokio::test]
    #[cfg(feature = "bundle-ui")]
    async fn test_bundled_ui_serving_spa_and_static_assets() {
        use tower::ServiceExt;

        let store = Arc::new(ServerStore::open_in_memory().unwrap());

        // 1. Test server with UI enabled (default) and GraphiQL enabled
        let state = AppState::with_options(store.clone(), true, true);
        let router = build_router(state);

        // GET / -> serves UI index.html
        let index_req = axum::http::Request::builder()
            .method("GET")
            .uri("/")
            .body(axum::body::Body::empty())
            .unwrap();
        let index_resp = router.clone().oneshot(index_req).await.unwrap();
        assert_eq!(index_resp.status(), StatusCode::OK);
        assert_eq!(
            index_resp.headers().get("content-type").unwrap(),
            "text/html; charset=utf-8"
        );
        let etag = index_resp
            .headers()
            .get("etag")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let body_bytes = axum::body::to_bytes(index_resp.into_body(), 1024 * 128)
            .await
            .unwrap();
        let html_str = String::from_utf8_lossy(&body_bytes);
        assert!(html_str.contains("<div id=\"root\"></div>"));
        assert!(html_str.contains("NotYetDone"));

        // GET / with matching If-None-Match -> 304 Not Modified
        let etag_req = axum::http::Request::builder()
            .method("GET")
            .uri("/")
            .header("if-none-match", &etag)
            .body(axum::body::Body::empty())
            .unwrap();
        let etag_resp = router.clone().oneshot(etag_req).await.unwrap();
        assert_eq!(etag_resp.status(), StatusCode::NOT_MODIFIED);

        // HEAD / -> 200 OK with empty body
        let head_req = axum::http::Request::builder()
            .method("HEAD")
            .uri("/")
            .body(axum::body::Body::empty())
            .unwrap();
        let head_resp = router.clone().oneshot(head_req).await.unwrap();
        assert_eq!(head_resp.status(), StatusCode::OK);
        let head_bytes = axum::body::to_bytes(head_resp.into_body(), 1024 * 128)
            .await
            .unwrap();
        assert!(head_bytes.is_empty());

        // Static asset: manifest.webmanifest
        let manifest_req = axum::http::Request::builder()
            .method("GET")
            .uri("/manifest.webmanifest")
            .body(axum::body::Body::empty())
            .unwrap();
        let manifest_resp = router.clone().oneshot(manifest_req).await.unwrap();
        assert_eq!(manifest_resp.status(), StatusCode::OK);
        assert_eq!(
            manifest_resp.headers().get("content-type").unwrap(),
            "application/manifest+json; charset=utf-8"
        );

        // Static asset: icon.svg
        let svg_req = axum::http::Request::builder()
            .method("GET")
            .uri("/icon.svg")
            .body(axum::body::Body::empty())
            .unwrap();
        let svg_resp = router.clone().oneshot(svg_req).await.unwrap();
        assert_eq!(svg_resp.status(), StatusCode::OK);
        assert_eq!(
            svg_resp.headers().get("content-type").unwrap(),
            "image/svg+xml"
        );

        // SPA Client-side routes (e.g. /today, /upcoming, /projects/123) -> fallback to index.html
        let spa_req = axum::http::Request::builder()
            .method("GET")
            .uri("/today")
            .body(axum::body::Body::empty())
            .unwrap();
        let spa_resp = router.clone().oneshot(spa_req).await.unwrap();
        assert_eq!(spa_resp.status(), StatusCode::OK);
        assert_eq!(
            spa_resp.headers().get("content-type").unwrap(),
            "text/html; charset=utf-8"
        );
        let spa_bytes = axum::body::to_bytes(spa_resp.into_body(), 1024 * 128)
            .await
            .unwrap();
        assert!(String::from_utf8_lossy(&spa_bytes).contains("<div id=\"root\"></div>"));

        // Missing file asset with extension -> 404
        let missing_req = axum::http::Request::builder()
            .method("GET")
            .uri("/assets/missing-file.js")
            .body(axum::body::Body::empty())
            .unwrap();
        let missing_resp = router.clone().oneshot(missing_req).await.unwrap();
        assert_eq!(missing_resp.status(), StatusCode::NOT_FOUND);

        // Missing API endpoint under /v1/ -> 404 JSON, NOT SPA index.html
        let api_missing_req = axum::http::Request::builder()
            .method("GET")
            .uri("/v1/nonexistent_endpoint")
            .body(axum::body::Body::empty())
            .unwrap();
        let api_missing_resp = router.clone().oneshot(api_missing_req).await.unwrap();
        assert_eq!(api_missing_resp.status(), StatusCode::NOT_FOUND);
        let api_bytes = axum::body::to_bytes(api_missing_resp.into_body(), 1024 * 128)
            .await
            .unwrap();
        assert!(!String::from_utf8_lossy(&api_bytes).contains("<html"));

        // GraphiQL endpoint /graphiql coexists when enable_graphiql is true
        let gql_req = axum::http::Request::builder()
            .method("GET")
            .uri("/graphiql")
            .body(axum::body::Body::empty())
            .unwrap();
        let gql_resp = router.clone().oneshot(gql_req).await.unwrap();
        assert_eq!(gql_resp.status(), StatusCode::OK);
        let gql_bytes = axum::body::to_bytes(gql_resp.into_body(), 1024 * 128)
            .await
            .unwrap();
        assert!(String::from_utf8_lossy(&gql_bytes).contains("GraphiQL"));

        // 2. Test server with UI explicitly disabled: serve_ui = false
        let disabled_state = AppState::with_options(store.clone(), false, false);
        let disabled_router = build_router(disabled_state);

        let off_req = axum::http::Request::builder()
            .method("GET")
            .uri("/")
            .body(axum::body::Body::empty())
            .unwrap();
        let off_resp = disabled_router.clone().oneshot(off_req).await.unwrap();
        assert_eq!(off_resp.status(), StatusCode::NOT_FOUND);

        let off_asset_req = axum::http::Request::builder()
            .method("GET")
            .uri("/manifest.webmanifest")
            .body(axum::body::Body::empty())
            .unwrap();
        let off_asset_resp = disabled_router.oneshot(off_asset_req).await.unwrap();
        assert_eq!(off_asset_resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_workspace_members_invitation_and_management() {
        let store = Arc::new(ServerStore::open_in_memory().unwrap());
        let state = AppState::new(store.clone());
        let router = build_router(state);

        // 1. Register Alice, Bob, Charlie, and Dave
        let alice = store
            .register_user_with_password("alice", "Alice Admin", Some("alice@example.com"), Some("secret123"), Some("alice-tok"))
            .unwrap();
        let bob = store
            .register_user_with_password("bob", "Bob Smith", Some("bob@example.com"), Some("secret123"), Some("bob-tok"))
            .unwrap();
        let charlie = store
            .register_user_with_password("charlie", "Charlie Brown", Some("charlie@example.com"), Some("secret123"), Some("charlie-tok"))
            .unwrap();
        let dave = store
            .register_user_with_password("dave", "Dave Miller", Some("dave@example.com"), Some("secret123"), Some("dave-tok"))
            .unwrap();

        let alice_uid = Uuid::parse_str(&alice.user.id).unwrap();
        let bob_uid = Uuid::parse_str(&bob.user.id).unwrap();
        let charlie_uid = Uuid::parse_str(&charlie.user.id).unwrap();
        let dave_uid = Uuid::parse_str(&dave.user.id).unwrap();

        let alice_tok = alice.api_token.clone();
        let bob_tok = bob.api_token.clone();

        // 2. Alice creates a workspace
        let ws_id = store.create_workspace(alice_uid, "Acme Corp").unwrap();

        // 3. Alice invites Bob by username as Workspace Admin
        let mem_bob = store
            .invite_workspace_member(alice_uid, ws_id, "bob", WorkspaceRole::Admin)
            .unwrap();
        assert_eq!(mem_bob.user_id, bob.user.id);
        assert_eq!(mem_bob.role, WorkspaceRole::Admin);

        // 4. Alice invites Charlie by email as Workspace Viewer
        let mem_charlie = store
            .invite_workspace_member(alice_uid, ws_id, "charlie@example.com", WorkspaceRole::Viewer)
            .unwrap();
        assert_eq!(mem_charlie.user_id, charlie.user.id);
        assert_eq!(mem_charlie.role, WorkspaceRole::Viewer);

        // 5. List members detail
        let members = store.list_workspace_members_detail(alice_uid, ws_id).unwrap();
        assert_eq!(members.len(), 3);
        assert_eq!(members[0].username, "alice");
        assert_eq!(members[0].role, WorkspaceRole::Owner);
        assert_eq!(members[1].username, "bob");
        assert_eq!(members[1].role, WorkspaceRole::Admin);
        assert_eq!(members[2].username, "charlie");
        assert_eq!(members[2].role, WorkspaceRole::Viewer);

        // 6. Bob (as workspace Admin) promotes Charlie to Editor
        let updated_charlie = store
            .update_workspace_member_role_detail(bob_uid, ws_id, charlie_uid, WorkspaceRole::Editor)
            .unwrap();
        assert_eq!(updated_charlie.role, WorkspaceRole::Editor);

        // 7. Charlie (as Editor) attempts to invite Dave -> Forbidden
        let err_invite = store.invite_workspace_member(charlie_uid, ws_id, "dave", WorkspaceRole::Viewer);
        assert!(matches!(err_invite, Err(ServerError::Forbidden(_))));

        // 8. Bob (Admin) attempts to remove Alice (Owner) -> Forbidden
        let err_remove_owner = store.remove_workspace_member_detail(bob_uid, ws_id, alice_uid);
        assert!(matches!(err_remove_owner, Err(ServerError::Forbidden(_))));

        // 9. Alice attempts to demote herself when sole owner -> BadRequest
        let err_demote_sole = store.update_workspace_member_role_detail(alice_uid, ws_id, alice_uid, WorkspaceRole::Editor);
        assert!(matches!(err_demote_sole, Err(ServerError::BadRequest(_))));

        // 10. Bob removes Charlie from workspace
        let removed = store.remove_workspace_member_detail(bob_uid, ws_id, charlie_uid).unwrap();
        assert!(removed);
        let members_after = store.list_workspace_members_detail(bob_uid, ws_id).unwrap();
        assert_eq!(members_after.len(), 2);

        // 11. REST API Verification
        // a) GET /v1/workspaces/:ws_id/members with Alice's token
        let req_list = axum::http::Request::builder()
            .method("GET")
            .uri(format!("/v1/workspaces/{ws_id}/members"))
            .header("Authorization", format!("Bearer {}", alice_tok))
            .body(axum::body::Body::empty())
            .unwrap();
        let resp_list = router.clone().oneshot(req_list).await.unwrap();
        assert_eq!(resp_list.status(), StatusCode::OK);
        let list_val: serde_json::Value = serde_json::from_slice(
            &axum::body::to_bytes(resp_list.into_body(), 1024 * 128).await.unwrap(),
        ).unwrap();
        assert_eq!(list_val.as_array().unwrap().len(), 2);

        // b) POST /v1/workspaces/:ws_id/members with Bob's token to invite Dave
        let req_add = axum::http::Request::builder()
            .method("POST")
            .uri(format!("/v1/workspaces/{ws_id}/members"))
            .header("Authorization", format!("Bearer {}", bob_tok))
            .header("Content-Type", "application/json")
            .body(axum::body::Body::from(
                serde_json::to_vec(&serde_json::json!({
                    "identifier": "dave",
                    "role": "editor"
                })).unwrap(),
            ))
            .unwrap();
        let resp_add = router.clone().oneshot(req_add).await.unwrap();
        assert_eq!(resp_add.status(), StatusCode::OK);
        let added_val: serde_json::Value = serde_json::from_slice(
            &axum::body::to_bytes(resp_add.into_body(), 1024 * 128).await.unwrap(),
        ).unwrap();
        assert_eq!(added_val["username"], "dave");
        assert_eq!(added_val["role"], "Editor");

        // c) PATCH /v1/workspaces/:ws_id/members/:dave_uid to promote Dave to Admin
        let req_patch = axum::http::Request::builder()
            .method("PATCH")
            .uri(format!("/v1/workspaces/{ws_id}/members/{dave_uid}"))
            .header("Authorization", format!("Bearer {}", alice_tok))
            .header("Content-Type", "application/json")
            .body(axum::body::Body::from(
                serde_json::to_vec(&serde_json::json!({
                    "role": "admin"
                })).unwrap(),
            ))
            .unwrap();
        let resp_patch = router.clone().oneshot(req_patch).await.unwrap();
        assert_eq!(resp_patch.status(), StatusCode::OK);
        let patch_val: serde_json::Value = serde_json::from_slice(
            &axum::body::to_bytes(resp_patch.into_body(), 1024 * 128).await.unwrap(),
        ).unwrap();
        assert_eq!(patch_val["role"], "Admin");

        // d) DELETE /v1/workspaces/:ws_id/members/:dave_uid
        let req_del = axum::http::Request::builder()
            .method("DELETE")
            .uri(format!("/v1/workspaces/{ws_id}/members/{dave_uid}"))
            .header("Authorization", format!("Bearer {}", alice_tok))
            .body(axum::body::Body::empty())
            .unwrap();
        let resp_del = router.clone().oneshot(req_del).await.unwrap();
        assert_eq!(resp_del.status(), StatusCode::OK);
    }

/// Synchronizes a local `NydClient` replica with `ServerStore` over the Two-Tier Multiplexed
/// Automerge Sync Protocol until convergence.
pub fn sync_client_with_server(
    client: &nyd_sdk::NydClient,
    server: &ServerStore,
    actor_id: Uuid,
    workspace_id: Uuid,
) -> Result<(), ServerError> {
    let mut server_session = PeerSyncSession::new();

    let hello = client
        .build_client_hello(workspace_id)
        .map_err(|e| ServerError::BadRequest(e.to_string()))?;

    let (last_seq, dirty_docs) = match hello {
        SyncWireMessage::ClientHello {
            last_seen_workspace_seq,
            dirty_documents,
            ..
        } => (last_seen_workspace_seq, dirty_documents),
        _ => unreachable!(),
    };

    let catalog = server.compute_delta_catalog(actor_id, workspace_id, last_seq, &dirty_docs)?;
    let active_docs = match catalog {
        SyncWireMessage::ServerDeltaCatalog {
            active_documents, ..
        } => active_documents,
        _ => unreachable!(),
    };

    for doc_ref in active_docs {
        for _round in 0..8 {
            let mut progressed = false;

            if let Some(client_frame) = client
                .generate_doc_sync_frame(workspace_id, doc_ref.document_id, doc_ref.entity_type)
                .map_err(|e| ServerError::BadRequest(e.to_string()))?
            {
                if let SyncWireMessage::DocSyncFrame {
                    sync_message_b64, ..
                } = client_frame
                {
                    progressed = true;
                    let server_replies = server.process_doc_sync_frame(
                        actor_id,
                        &mut server_session,
                        workspace_id,
                        doc_ref.document_id,
                        doc_ref.entity_type,
                        &sync_message_b64,
                    )?;
                    for reply in server_replies {
                        if let Some(next_client_frame) = client
                            .receive_server_frame(&reply)
                            .map_err(|e| ServerError::BadRequest(e.to_string()))?
                        {
                            if let SyncWireMessage::DocSyncFrame {
                                sync_message_b64: next_b64,
                                ..
                            } = next_client_frame
                            {
                                let more_replies = server.process_doc_sync_frame(
                                    actor_id,
                                    &mut server_session,
                                    workspace_id,
                                    doc_ref.document_id,
                                    doc_ref.entity_type,
                                    &next_b64,
                                )?;
                                for mr in more_replies {
                                    client
                                        .receive_server_frame(&mr)
                                        .map_err(|e| ServerError::BadRequest(e.to_string()))?;
                                }
                            }
                        }
                    }
                }
            }

            if let Some(server_frame) = server.generate_server_sync_frame(
                actor_id,
                &mut server_session,
                workspace_id,
                doc_ref.document_id,
                doc_ref.entity_type,
            )? {
                progressed = true;
                if let Some(SyncWireMessage::DocSyncFrame {
                    sync_message_b64, ..
                }) = client
                    .receive_server_frame(&server_frame)
                    .map_err(|e| ServerError::BadRequest(e.to_string()))?
                {
                    let replies = server.process_doc_sync_frame(
                        actor_id,
                        &mut server_session,
                        workspace_id,
                        doc_ref.document_id,
                        doc_ref.entity_type,
                        &sync_message_b64,
                    )?;
                    for r in replies {
                        client
                            .receive_server_frame(&r)
                            .map_err(|e| ServerError::BadRequest(e.to_string()))?;
                    }
                }
            }

            if !progressed {
                break;
            }
        }
    }

    Ok(())
}

#[tokio::test]
async fn test_foreign_sync_ids_indexing_and_rest_import_export() {
    let server = Arc::new(ServerStore::open_in_memory().unwrap());
    let router = build_router(AppState::new(server.clone()));

    // 1. Register user and obtain token
    let signup_payload = serde_json::json!({
        "username": "syncuser",
        "display_name": "Sync User",
        "email": "sync@example.com",
        "password": "Password123!",
        "token_name": "test-token"
    });
    let signup_res = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/users")
                .header("content-type", "application/json")
                .body(Body::from(signup_payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(signup_res.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(signup_res.into_body(), usize::MAX).await.unwrap();
    let reg: RegisteredUserResponse = serde_json::from_slice(&bytes).unwrap();
    let token = reg.api_token;
    let user_id = reg.user.id;
    let ws_id = reg.default_workspace.id;
    let user_uuid = Uuid::parse_str(&user_id).unwrap();
    let ws_uuid = Uuid::parse_str(&ws_id).unwrap();

    // 2. Import Todoist payload via REST API
    let todoist_payload = serde_json::json!({
        "projects": [
            {
                "id": "proj-td-1",
                "name": "Backend Refactor",
                "is_favorite": false
            }
        ],
        "items": [
            {
                "id": "task-td-1",
                "project_id": "proj-td-1",
                "content": "Implement Foreign Sync IDs",
                "description": "Store foreign IDs in Automerge map and index them",
                "checked": false,
                "priority": 4, // Todoist priority 4 = NotYetDone priority 1
                "due": {
                    "date": "2026-11-20",
                    "is_recurring": false
                }
            },
            {
                "id": "task-td-2",
                "project_id": "proj-td-1",
                "content": "Write integration tests",
                "description": "Verify import/export roundtrip",
                "checked": true,
                "priority": 1
            }
        ]
    });

    let import_res = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/v1/workspaces/{ws_id}/import/todoist"))
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(todoist_payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(import_res.status(), StatusCode::OK);
    let import_bytes = axum::body::to_bytes(import_res.into_body(), usize::MAX).await.unwrap();
    let import_json: serde_json::Value = serde_json::from_slice(&import_bytes).unwrap();
    assert_eq!(import_json["projects_created"], 1);
    assert_eq!(import_json["tasks_created"], 2);

    // 3. Verify server lookup index finds them
    let found_proj = server
        .find_by_foreign_sync_id(&ws_id, "project", "todoist", "proj-td-1")
        .unwrap();
    assert!(found_proj.is_some(), "Project should be indexed by foreign sync ID");
    let proj_uuid = Uuid::parse_str(&found_proj.unwrap()).unwrap();
    let proj_view = server.get_project(user_uuid, ws_uuid, proj_uuid).unwrap();
    assert_eq!(proj_view.name, "Backend Refactor");

    let found_task = server
        .find_by_foreign_sync_id(&ws_id, "task", "todoist", "task-td-1")
        .unwrap();
    assert!(found_task.is_some(), "Task should be indexed by foreign sync ID");
    let task_uuid = Uuid::parse_str(&found_task.unwrap()).unwrap();
    let task_view = server.get_task(user_uuid, ws_uuid, task_uuid).unwrap();
    assert_eq!(task_view.title, "Implement Foreign Sync IDs");
    assert_eq!(task_view.priority, Some(1));

    // 4. Test REST export endpoint
    let export_res = router
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/v1/workspaces/{ws_id}/export/todoist"))
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(export_res.status(), StatusCode::OK);
    let export_bytes = axum::body::to_bytes(export_res.into_body(), usize::MAX).await.unwrap();
    let export_json: serde_json::Value = serde_json::from_slice(&export_bytes).unwrap();
    let export_projects = export_json["projects"].as_array().unwrap();
    assert_eq!(export_projects.len(), 1);
    assert_eq!(export_projects[0]["id"], "proj-td-1");

    let export_tasks = export_json["tasks"].as_array().unwrap();
    assert_eq!(export_tasks.len(), 2);
    assert!(export_tasks.iter().any(|t| t["id"] == "task-td-1" && t["priority"] == 4));

    // 5. Test sync to offline client and client-side foreign lookup
    let client = NydClient::open_in_memory(user_id.to_string()).unwrap();
    sync_client_with_server(&client, &server, user_uuid, ws_uuid).unwrap();

    let client_task = client
        .find_by_foreign_sync_id(ws_id.to_string(), "task".into(), "todoist".into(), "task-td-1".into())
        .unwrap();
    assert_eq!(client_task, Some(task_uuid.to_string()));

    // 6. Update task on client with an amazing_todolist foreign ID and sync back to server
    let mut fids = std::collections::HashMap::new();
    fids.insert("todoist".into(), "task-td-1".into());
    fids.insert("amazing_todolist".into(), "AT-101".into());
    client
        .update_task(UpdateTaskInput {
            workspace_id: ws_id.to_string(),
            task_id: task_uuid.to_string(),
            foreign_sync_ids: fids,
            ..Default::default()
        })
        .unwrap();

    sync_client_with_server(&client, &server, user_uuid, ws_uuid).unwrap();

    // Verify server index updated to reflect the new amazing_todolist foreign sync ID
    let found_at = server
        .find_by_foreign_sync_id(&ws_id, "task", "amazing_todolist", "AT-101")
        .unwrap();
    assert_eq!(found_at, Some(task_uuid.to_string()));
}

#[tokio::test]
async fn test_rich_task_filtering_and_saved_filters_rest_and_graphql() {
    let store = Arc::new(ServerStore::open_in_memory().unwrap());
    let app_state = AppState::new(store.clone());
    let router = build_router(app_state);

    // 1. Register user
    let reg_req = Request::builder()
        .method("POST")
        .uri("/v1/auth/register")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::json!({
                "username": "filter_tester",
                "display_name": "Filter Tester"
            })
            .to_string(),
        ))
        .unwrap();
    let reg_resp = router.clone().oneshot(reg_req).await.unwrap();
    assert_eq!(reg_resp.status(), StatusCode::OK);
    let reg_bytes = axum::body::to_bytes(reg_resp.into_body(), usize::MAX).await.unwrap();
    let reg: RegisteredUserResponse = serde_json::from_slice(&reg_bytes).unwrap();
    let auth_header = format!("Bearer {}", reg.api_token);
    let ws_id = Uuid::parse_str(&reg.default_workspace.id).unwrap();
    let user_id = Uuid::parse_str(&reg.user.id).unwrap();

    // 2. Create parent + child projects & tasks
    let p_root = store
        .command_create_project(user_id, ws_id, "Engineering", "", None)
        .unwrap();
    let p_child = store
        .command_create_project(user_id, ws_id, "Backend", "", Some(Uuid::parse_str(&p_root.id).unwrap()))
        .unwrap();

    let t1 = store
        .command_create_task(user_id, ws_id, Some(Uuid::parse_str(&p_root.id).unwrap()), "Fix login", "Auth bug", Some(1))
        .unwrap();
    store
        .command_update_task(
            user_id,
            nyd_core::UpdateTaskInput {
                workspace_id: ws_id.to_string(),
                task_id: t1.id.clone(),
                add_labels: vec!["urgent".into()],
                ..Default::default()
            },
        )
        .unwrap();

    let _t2 = store
        .command_create_task(user_id, ws_id, Some(Uuid::parse_str(&p_child.id).unwrap()), "Write migration", "SQLite schema", Some(2))
        .unwrap();

    // 3. REST GET /v1/workspaces/:ws_id/tasks?filter=##Engineering & !@urgent
    let rest_req = Request::builder()
        .method("GET")
        .uri(format!("/v1/workspaces/{}/tasks?filter=%23%23Engineering%20%26%20!%40urgent", ws_id))
        .header("authorization", &auth_header)
        .body(Body::empty())
        .unwrap();
    let rest_resp = router.clone().oneshot(rest_req).await.unwrap();
    assert_eq!(rest_resp.status(), StatusCode::OK);
    let rest_bytes = axum::body::to_bytes(rest_resp.into_body(), usize::MAX).await.unwrap();
    let rest_tasks: Vec<nyd_core::TaskView> = serde_json::from_slice(&rest_bytes).unwrap();
    assert_eq!(rest_tasks.len(), 1);
    assert_eq!(rest_tasks[0].title, "Write migration");

    // 4. REST Saved Filters CRUD
    let create_flt_req = Request::builder()
        .method("POST")
        .uri(format!("/v1/workspaces/{}/filters", ws_id))
        .header("authorization", &auth_header)
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::json!({
                "name": "Urgent Eng",
                "query": "##Engineering & @urgent",
                "color": "#ef4444"
            })
            .to_string(),
        ))
        .unwrap();
    let create_flt_resp = router.clone().oneshot(create_flt_req).await.unwrap();
    assert_eq!(create_flt_resp.status(), StatusCode::CREATED);
    let flt_bytes = axum::body::to_bytes(create_flt_resp.into_body(), usize::MAX).await.unwrap();
    let flt_json: serde_json::Value = serde_json::from_slice(&flt_bytes).unwrap();
    let flt_id = flt_json["id"].as_str().unwrap().to_string();

    // 5. GraphQL workspace { filters, tasks(filter: "...") }
    let gql_req = Request::builder()
        .method("POST")
        .uri("/v1/graphql")
        .header("authorization", &auth_header)
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::json!({
                "query": format!(
                    r###"query {{ workspace(id: "{}") {{ filters {{ id name query }} tasks(filter: "##Engineering & @urgent") {{ nodes {{ title }} }} }} }}"###,
                    ws_id
                )
            })
            .to_string(),
        ))
        .unwrap();
    let gql_resp = router.clone().oneshot(gql_req).await.unwrap();
    assert_eq!(gql_resp.status(), StatusCode::OK);
    let gql_bytes = axum::body::to_bytes(gql_resp.into_body(), usize::MAX).await.unwrap();
    let gql_json: serde_json::Value = serde_json::from_slice(&gql_bytes).unwrap();
    assert_eq!(gql_json["data"]["workspace"]["filters"][0]["id"], flt_id);
    assert_eq!(gql_json["data"]["workspace"]["tasks"]["nodes"].as_array().unwrap().len(), 1);
    assert_eq!(gql_json["data"]["workspace"]["tasks"]["nodes"][0]["title"], "Fix login");
}
