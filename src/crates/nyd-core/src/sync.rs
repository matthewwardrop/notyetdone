use std::collections::HashMap;

use automerge::{
    sync::{self, SyncDoc},
    AutoCommit,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use crate::{inspect_document_metadata, CoreError, EntityType};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("Core error: {0}")]
    Core(#[from] CoreError),
    #[error("Automerge error: {0}")]
    Automerge(#[from] automerge::AutomergeError),
    #[error("Sync decode error: {0}")]
    Decode(String),
    #[error("Unauthorized sync mutation: {0}")]
    Unauthorized(String),
    #[error("Workspace mismatch: expected {expected}, found {found}")]
    WorkspaceMismatch { expected: Uuid, found: Uuid },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirtyDocRef {
    pub document_id: Uuid,
    pub entity_type: EntityType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SyncWireMessage {
    /// Tier 1: Client announces its last seen workspace sequence watermark and any locally dirty document IDs.
    ClientHello {
        workspace_id: Uuid,
        last_seen_workspace_seq: u64,
        dirty_documents: Vec<DirtyDocRef>,
    },
    /// Tier 1 response: Server replies with its current watermark and the active document set requiring Automerge sync.
    ServerDeltaCatalog {
        workspace_id: Uuid,
        server_workspace_seq: u64,
        active_documents: Vec<DirtyDocRef>,
    },
    /// Tier 2: Per-document Automerge sync message frame.
    DocSyncFrame {
        workspace_id: Uuid,
        document_id: Uuid,
        entity_type: EntityType,
        sync_message_b64: String,
        server_workspace_seq: Option<u64>,
    },
    /// Tier 2 durability acknowledgement sent after server commits changes.
    DocSyncAck {
        workspace_id: Uuid,
        document_id: Uuid,
        server_workspace_seq: u64,
    },
    /// Error frame when a document change is rejected (e.g. Viewer attempting write).
    SyncErrorFrame {
        workspace_id: Uuid,
        document_id: Option<Uuid>,
        message: String,
    },
}

/// Manages per-document `automerge::sync::State` for a connected peer session.
#[derive(Default)]
pub struct PeerSyncSession {
    states: HashMap<Uuid, sync::State>,
}

impl PeerSyncSession {
    pub fn new() -> Self {
        Self {
            states: HashMap::new(),
        }
    }

    pub fn state_mut(&mut self, doc_id: Uuid) -> &mut sync::State {
        self.states.entry(doc_id).or_default()
    }

    /// Generates the next Automerge sync message (`base64`-encoded) for `doc_id`, if any changes or
    /// heads need to be communicated to the peer.
    pub fn generate_sync_frame(
        &mut self,
        workspace_id: Uuid,
        document_id: Uuid,
        entity_type: EntityType,
        doc: &mut AutoCommit,
        server_workspace_seq: Option<u64>,
    ) -> Option<SyncWireMessage> {
        let state = self.state_mut(document_id);
        let msg = doc.sync().generate_sync_message(state)?;
        let encoded = BASE64.encode(msg.encode());
        Some(SyncWireMessage::DocSyncFrame {
            workspace_id,
            document_id,
            entity_type,
            sync_message_b64: encoded,
            server_workspace_seq,
        })
    }

    /// Applies an incoming `base64`-encoded Automerge sync message to `doc`.
    ///
    /// Returns `Ok(true)` if the document's heads changed (meaning new changes were integrated
    /// and must be persisted & re-projected).
    pub fn receive_sync_frame(
        &mut self,
        expected_workspace_id: Uuid,
        document_id: Uuid,
        expected_entity_type: EntityType,
        doc: &mut AutoCommit,
        sync_message_b64: &str,
        allow_writes: bool,
    ) -> Result<bool, SyncError> {
        let raw = BASE64
            .decode(sync_message_b64)
            .map_err(|e| SyncError::Decode(e.to_string()))?;
        let msg = sync::Message::decode(&raw).map_err(|e| SyncError::Decode(e.to_string()))?;

        // Authorization invariant: Viewers can send sync messages with heads/need to pull changes,
        // but must not push non-empty change chunks.
        if !allow_writes && !msg.changes.is_empty() {
            return Err(SyncError::Unauthorized(format!(
                "peer is not authorized to push changes to document {document_id}"
            )));
        }

        let before_heads = doc.get_heads();
        let state = self.state_mut(document_id);
        doc.sync().receive_sync_message(state, msg)?;
        let after_heads = doc.get_heads();

        if before_heads != after_heads {
            let bytes = doc.save();
            let (id, ws_id, entity_type) = inspect_document_metadata(&bytes)?;
            if ws_id != expected_workspace_id {
                return Err(SyncError::WorkspaceMismatch {
                    expected: expected_workspace_id,
                    found: ws_id,
                });
            }
            if id != document_id || entity_type != expected_entity_type {
                return Err(SyncError::Decode(
                    "document metadata mismatch after applying sync message".into(),
                ));
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TaskDocument;

    #[test]
    fn test_automerge_sync_protocol_convergence_and_viewer_rejection() {
        let ws_id = Uuid::new_v4();
        let task_id = Uuid::new_v4();

        let mut client_task = TaskDocument::new(
            task_id,
            ws_id,
            "Initial task",
            "Line 1",
            "V",
            "2026-11-09T10:00:00Z",
        )
        .unwrap();

        let mut server_doc = AutoCommit::new();
        let mut client_session = PeerSyncSession::new();
        let mut server_session = PeerSyncSession::new();

        // Sync initial document from client to server
        for _ in 0..6 {
            if let Some(SyncWireMessage::DocSyncFrame {
                sync_message_b64, ..
            }) = client_session.generate_sync_frame(
                ws_id,
                task_id,
                EntityType::Task,
                client_task.doc_mut(),
                None,
            ) {
                server_session
                    .receive_sync_frame(
                        ws_id,
                        task_id,
                        EntityType::Task,
                        &mut server_doc,
                        &sync_message_b64,
                        true,
                    )
                    .unwrap();
            }

            if let Some(SyncWireMessage::DocSyncFrame {
                sync_message_b64, ..
            }) = server_session.generate_sync_frame(
                ws_id,
                task_id,
                EntityType::Task,
                &mut server_doc,
                Some(1),
            ) {
                client_session
                    .receive_sync_frame(
                        ws_id,
                        task_id,
                        EntityType::Task,
                        client_task.doc_mut(),
                        &sync_message_b64,
                        true,
                    )
                    .unwrap();
            }
        }

        assert_eq!(client_task.doc_mut().get_heads(), server_doc.get_heads());

        // Now test that if client modifies the task and tries to sync as a read-only Viewer (`allow_writes = false`),
        // the server rejects the mutation frame!
        client_task
            .set_title("Unauthorized title edit", "2026-11-09T10:05:00Z")
            .unwrap();

        let frame = client_session
            .generate_sync_frame(ws_id, task_id, EntityType::Task, client_task.doc_mut(), None)
            .unwrap();

        if let SyncWireMessage::DocSyncFrame {
            sync_message_b64, ..
        } = frame
        {
            let res = server_session.receive_sync_frame(
                ws_id,
                task_id,
                EntityType::Task,
                &mut server_doc,
                &sync_message_b64,
                false, // Viewer role!
            );
            assert!(matches!(res, Err(SyncError::Unauthorized(_))));
        } else {
            panic!("expected DocSyncFrame");
        }
    }
}
