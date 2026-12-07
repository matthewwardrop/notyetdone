use futures_util::{SinkExt, StreamExt};
use nyd_sdk::{NydClient, SyncResult};
use nyd_core::SyncWireMessage;
use std::time::Duration;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::header::{HeaderValue, AUTHORIZATION};
use tokio_tungstenite::tungstenite::Message as WsMessage;
use uuid::Uuid;

pub async fn run_sync(
    client: &NydClient,
    server_url: &str,
    token: Option<&str>,
    workspace_id: Uuid,
) -> Result<SyncResult, Box<dyn std::error::Error>> {
    let ws_base = server_url
        .replace("http://", "ws://")
        .replace("https://", "wss://");

    let ws_url = match token {
        Some(tok) => format!("{}/v1/ws/sync?token={}", ws_base.trim_end_matches('/'), tok),
        None => format!("{}/v1/ws/sync", ws_base.trim_end_matches('/')),
    };

    let mut request = ws_url.into_client_request()?;
    if let Some(tok) = token {
        request.headers_mut().insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {tok}"))?,
        );
    }

    let (mut ws_stream, _) = tokio_tungstenite::connect_async(request).await?;

    let hello = client.build_client_hello(workspace_id)?;
    let (last_seq, dirty_docs) = match &hello {
        SyncWireMessage::ClientHello {
            last_seen_workspace_seq,
            dirty_documents,
            ..
        } => (*last_seen_workspace_seq, dirty_documents.clone()),
        _ => (0, Vec::new()),
    };

    let mut frames_sent = 0u32;
    let mut frames_received = 0u32;
    let mut active_count = 0u32;

    ws_stream
        .send(WsMessage::Text(serde_json::to_string(&hello)?))
        .await?;
    frames_sent += 1;

    let mut received_catalog = false;
    let mut pending_acks = dirty_docs.len();

    // Exchange frames with server
    let timeout_duration = Duration::from_millis(2000);
    loop {
        let msg = match tokio::time::timeout(timeout_duration, ws_stream.next()).await {
            Ok(Some(Ok(m))) => m,
            Ok(Some(Err(e))) => return Err(Box::new(e)),
            Ok(None) => break, // Connection closed cleanly
            Err(_) => {
                // Timeout reached; if we received catalog and dirty count is 0, we are done
                if received_catalog {
                    let dirty_rem = client
                        .dirty_document_count(workspace_id.to_string())
                        .unwrap_or(0);
                    if dirty_rem == 0 || pending_acks == 0 {
                        break;
                    }
                }
                break;
            }
        };

        if let WsMessage::Text(text) = msg {
            let frame: SyncWireMessage = serde_json::from_str(&text)?;
            frames_received += 1;

            match frame {
                SyncWireMessage::ServerDeltaCatalog {
                    active_documents,
                    server_workspace_seq,
                    ..
                } => {
                    received_catalog = true;
                    active_count = active_documents.len() as u32;

                    // If server seq is greater, advance local watermark
                    if active_documents.is_empty() {
                        let _ = client.advance_workspace_seq(workspace_id.to_string(), server_workspace_seq);
                    }

                    // For every active document, send local sync frame if we have heads/changes
                    for doc_ref in active_documents {
                        if let Ok(Some(client_frame)) = client.generate_doc_sync_frame(
                            workspace_id,
                            doc_ref.document_id,
                            doc_ref.entity_type,
                        ) {
                            ws_stream
                                .send(WsMessage::Text(serde_json::to_string(&client_frame)?))
                                .await?;
                            frames_sent += 1;
                        }
                    }

                    // Also send sync frames for our dirty documents that may not be in server's catalog yet
                    for doc_ref in &dirty_docs {
                        if let Ok(Some(client_frame)) = client.generate_doc_sync_frame(
                            workspace_id,
                            doc_ref.document_id,
                            doc_ref.entity_type,
                        ) {
                            ws_stream
                                .send(WsMessage::Text(serde_json::to_string(&client_frame)?))
                                .await?;
                            frames_sent += 1;
                        }
                    }
                }
                SyncWireMessage::DocSyncFrame { .. } => {
                    if let Ok(Some(reply)) = client.receive_server_frame(&frame) {
                        ws_stream
                            .send(WsMessage::Text(serde_json::to_string(&reply)?))
                            .await?;
                        frames_sent += 1;
                    }
                }
                SyncWireMessage::DocSyncAck { .. } => {
                    let _ = client.receive_server_frame(&frame);
                    if pending_acks > 0 {
                        pending_acks -= 1;
                    }
                }
                SyncWireMessage::SyncErrorFrame { message, .. } => {
                    return Err(format!("Server sync error: {message}").into());
                }
                _ => {}
            }
        }
    }

    let current_seq = client
        .last_seen_workspace_seq(workspace_id.to_string())
        .unwrap_or(last_seq);

    let _ = ws_stream.close(None).await;

    Ok(SyncResult {
        workspace_id: workspace_id.to_string(),
        last_seen_workspace_seq: current_seq,
        active_documents_count: active_count,
        frames_sent,
        frames_received,
    })
}
