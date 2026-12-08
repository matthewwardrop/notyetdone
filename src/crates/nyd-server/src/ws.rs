use std::sync::Arc;

use axum::{
    extract::{
        ws::{Message as WsMessage, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use futures_util::{SinkExt, StreamExt};
use nyd_core::{PeerSyncSession, SyncWireMessage};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::ServerError;
use crate::graphql::{GraphQlLoaders, LoaderStats};
use crate::rest::extract_actor_id;
use crate::router::AppState;

pub async fn graphql_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<async_graphql::Request>,
) -> Result<Json<async_graphql::Response>, ServerError> {
    let actor_id = extract_actor_id(&state.store, &headers)?;
    let stats = Arc::new(LoaderStats::default());
    let loaders = GraphQlLoaders::new(state.store.clone(), actor_id, stats);
    let gql_req = req.data(actor_id).data(loaders);
    Ok(Json(state.graphql_schema.execute(gql_req).await))
}

pub async fn graphql_ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<WsAuthQuery>,
) -> impl IntoResponse {
    let actor_id = if let Some(tok) = &query.token {
        state.store.authenticate_token(tok).ok()
    } else if let Some(uid) = query.user_id {
        if state.store.is_user_active(uid).unwrap_or(false) {
            Some(uid)
        } else {
            None
        }
    } else {
        extract_actor_id(&state.store, &headers).ok()
    };

    let actor_id = match actor_id {
        Some(uid) => uid,
        None => return StatusCode::UNAUTHORIZED.into_response(),
    };

    let mut selected_protocol = None;
    if let Some(proto) = headers.get("sec-websocket-protocol").and_then(|v| v.to_str().ok()) {
        if proto.contains("graphql-transport-ws") {
            selected_protocol = Some("graphql-transport-ws");
        } else if proto.contains("graphql-ws") {
            selected_protocol = Some("graphql-ws");
        }
    }

    let upgrade = if let Some(p) = selected_protocol {
        ws.protocols([p])
    } else {
        ws
    };

    upgrade.on_upgrade(move |socket| handle_graphql_ws_socket(socket, state, actor_id, selected_protocol))
}

pub async fn handle_graphql_ws_socket(
    socket: WebSocket,
    state: AppState,
    default_actor_id: Uuid,
    protocol: Option<&'static str>,
) {
    let (mut ws_sink, mut ws_stream) = socket.split();
    let (out_tx, mut out_rx) = tokio::sync::mpsc::channel::<WsMessage>(128);

    let write_handle = tokio::spawn(async move {
        while let Some(msg) = out_rx.recv().await {
            if ws_sink.send(msg).await.is_err() {
                break;
            }
        }
    });

    let mut active_subs: std::collections::HashMap<String, tokio::task::JoinHandle<()>> =
        std::collections::HashMap::new();
    let is_transport_ws = protocol.map(|p| p.contains("transport")).unwrap_or(true);
    let mut actor_id = default_actor_id;

    while let Some(Ok(msg)) = ws_stream.next().await {
        let text = match msg {
            WsMessage::Text(t) => t,
            WsMessage::Close(_) => break,
            _ => continue,
        };

        let parsed: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let msg_type = parsed.get("type").and_then(|t| t.as_str()).unwrap_or("");

        match msg_type {
            "connection_init" => {
                if let Some(payload) = parsed.get("payload") {
                    let maybe_token = payload
                        .get("token")
                        .or_else(|| payload.get("authToken"))
                        .and_then(|t| t.as_str())
                        .or_else(|| {
                            payload
                                .get("authorization")
                                .or_else(|| payload.get("Authorization"))
                                .and_then(|a| a.as_str())
                                .and_then(|s| s.strip_prefix("Bearer ").or(Some(s)))
                        });
                    if let Some(tok) = maybe_token {
                        if let Ok(uid) = state.store.authenticate_token(tok) {
                            actor_id = uid;
                        }
                    } else if let Some(uid_str) = payload
                        .get("user_id")
                        .or_else(|| payload.get("x-user-id"))
                        .and_then(|u| u.as_str())
                    {
                        if let Ok(uid) = Uuid::parse_str(uid_str) {
                            actor_id = uid;
                        }
                    }
                }
                let ack = serde_json::json!({ "type": "connection_ack" });
                let _ = out_tx.send(WsMessage::Text(ack.to_string())).await;
            }
            "ping" => {
                let pong = serde_json::json!({ "type": "pong" });
                let _ = out_tx.send(WsMessage::Text(pong.to_string())).await;
            }
            "subscribe" | "start" => {
                let sub_id = parsed
                    .get("id")
                    .and_then(|i| i.as_str())
                    .unwrap_or("")
                    .to_string();
                if sub_id.is_empty() {
                    continue;
                }

                if let Some(old) = active_subs.remove(&sub_id) {
                    old.abort();
                }

                let payload = parsed.get("payload").cloned().unwrap_or(serde_json::Value::Null);
                let query = payload
                    .get("query")
                    .and_then(|q| q.as_str())
                    .unwrap_or("")
                    .to_string();
                if query.is_empty() {
                    continue;
                }

                let mut req = async_graphql::Request::new(query);
                if let Some(vars) = payload.get("variables").cloned() {
                    req = req.variables(async_graphql::Variables::from_json(vars));
                }
                if let Some(op) = payload.get("operationName").and_then(|o| o.as_str()) {
                    req = req.operation_name(op);
                }

                let stats = Arc::new(LoaderStats::default());
                let loaders = GraphQlLoaders::new(state.store.clone(), actor_id, stats);
                req = req.data(actor_id).data(loaders).data(state.clone());

                let schema = state.graphql_schema.clone();
                let sub_out_tx = out_tx.clone();
                let sub_id_clone = sub_id.clone();

                let sub_handle = tokio::spawn(async move {
                    let mut stream = schema.execute_stream(req);
                    while let Some(resp) = stream.next().await {
                        let out_msg = if is_transport_ws {
                            serde_json::json!({
                                "id": sub_id_clone,
                                "type": "next",
                                "payload": resp
                            })
                        } else {
                            serde_json::json!({
                                "id": sub_id_clone,
                                "type": "data",
                                "payload": resp
                            })
                        };
                        if sub_out_tx.send(WsMessage::Text(out_msg.to_string())).await.is_err() {
                            return;
                        }
                    }
                    let comp_msg = serde_json::json!({
                        "id": sub_id_clone,
                        "type": "complete"
                    });
                    let _ = sub_out_tx.send(WsMessage::Text(comp_msg.to_string())).await;
                });

                active_subs.insert(sub_id, sub_handle);
            }
            "complete" | "stop" => {
                if let Some(id) = parsed.get("id").and_then(|i| i.as_str()) {
                    if let Some(handle) = active_subs.remove(id) {
                        handle.abort();
                    }
                }
            }
            _ => {}
        }
    }

    for (_, handle) in active_subs {
        handle.abort();
    }
    write_handle.abort();
}

#[derive(Deserialize)]
pub struct WsAuthQuery {
    pub user_id: Option<Uuid>,
    pub token: Option<String>,
}

pub async fn ws_sync_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<WsAuthQuery>,
) -> Result<impl IntoResponse, ServerError> {
    let actor_id = if let Some(tok) = &query.token {
        state.store.authenticate_token(tok)?
    } else if let Some(uid) = query.user_id {
        uid
    } else {
        extract_actor_id(&state.store, &headers)?
    };
    Ok(ws.on_upgrade(move |socket| handle_ws_sync(socket, state, actor_id)))
}

pub async fn handle_ws_sync(mut socket: WebSocket, state: AppState, actor_id: Uuid) {
    let mut session = PeerSyncSession::new();

    while let Some(Ok(WsMessage::Text(text))) = socket.next().await {
        let incoming: Result<SyncWireMessage, _> = serde_json::from_str(&text);
        let Ok(msg) = incoming else {
            continue;
        };

        match msg {
            SyncWireMessage::ClientHello {
                workspace_id,
                last_seen_workspace_seq,
                dirty_documents,
            } => {
                let store = state.store.clone();
                let mut sess = std::mem::replace(&mut session, PeerSyncSession::new());
                let join_res = tokio::task::spawn_blocking(move || {
                    let catalog_res = store.compute_delta_catalog(
                        actor_id,
                        workspace_id,
                        last_seen_workspace_seq,
                        &dirty_documents,
                    );
                    let frames_res = catalog_res.map(|catalog| {
                        let active_docs = match &catalog {
                            SyncWireMessage::ServerDeltaCatalog {
                                active_documents, ..
                            } => active_documents.clone(),
                            _ => Vec::new(),
                        };
                        let mut frames = Vec::with_capacity(active_docs.len());
                        for doc_ref in active_docs {
                            if let Ok(Some(frame)) = store.generate_server_sync_frame(
                                actor_id,
                                &mut sess,
                                workspace_id,
                                doc_ref.document_id,
                                doc_ref.entity_type,
                            ) {
                                frames.push(frame);
                            }
                        }
                        (catalog, frames)
                    });
                    (sess, frames_res)
                })
                .await;

                match join_res {
                    Ok((sess, Ok((catalog, frames)))) => {
                        session = sess;
                        let _ = socket
                            .send(WsMessage::Text(serde_json::to_string(&catalog).unwrap()))
                            .await;
                        for frame in frames {
                            let _ = socket
                                .send(WsMessage::Text(serde_json::to_string(&frame).unwrap()))
                                .await;
                        }
                    }
                    Ok((sess, Err(e))) => {
                        session = sess;
                        let err_frame = SyncWireMessage::SyncErrorFrame {
                            workspace_id,
                            document_id: None,
                            message: e.to_string(),
                        };
                        let _ = socket
                            .send(WsMessage::Text(serde_json::to_string(&err_frame).unwrap()))
                            .await;
                    }
                    Err(e) => {
                        let err_frame = SyncWireMessage::SyncErrorFrame {
                            workspace_id,
                            document_id: None,
                            message: format!("Sync worker failed: {e}"),
                        };
                        let _ = socket
                            .send(WsMessage::Text(serde_json::to_string(&err_frame).unwrap()))
                            .await;
                    }
                }
            }
            SyncWireMessage::DocSyncFrame {
                workspace_id,
                document_id,
                entity_type,
                sync_message_b64,
                ..
            } => {
                let store = state.store.clone();
                let mut sess = std::mem::replace(&mut session, PeerSyncSession::new());
                let join_res = tokio::task::spawn_blocking(move || {
                    let res = store.process_doc_sync_frame(
                        actor_id,
                        &mut sess,
                        workspace_id,
                        document_id,
                        entity_type,
                        &sync_message_b64,
                    );
                    (sess, res)
                })
                .await;

                match join_res {
                    Ok((sess, Ok(replies))) => {
                        session = sess;
                        for reply in replies {
                            let _ = socket
                                .send(WsMessage::Text(serde_json::to_string(&reply).unwrap()))
                                .await;
                        }
                    }
                    Ok((sess, Err(e))) => {
                        session = sess;
                        let err_frame = SyncWireMessage::SyncErrorFrame {
                            workspace_id,
                            document_id: Some(document_id),
                            message: e.to_string(),
                        };
                        let _ = socket
                            .send(WsMessage::Text(serde_json::to_string(&err_frame).unwrap()))
                            .await;
                    }
                    Err(e) => {
                        let err_frame = SyncWireMessage::SyncErrorFrame {
                            workspace_id,
                            document_id: Some(document_id),
                            message: format!("Sync worker failed: {e}"),
                        };
                        let _ = socket
                            .send(WsMessage::Text(serde_json::to_string(&err_frame).unwrap()))
                            .await;
                    }
                }
            }
            _ => {}
        }
    }
}

