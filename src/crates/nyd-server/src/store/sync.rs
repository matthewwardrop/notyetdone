use std::collections::BTreeSet;
use automerge::AutoCommit;
use chrono::Utc;
use uuid::Uuid;

use crate::db::{self, TxGuard};
use crate::{
    DirtyDocRef, EntityType,
    GqlWorkspaceEvent, PeerSyncSession,
    ServerError, SyncWireMessage,
};

use super::projection::persist_and_project_document;
use super::workspaces::get_member_role_tx;
use super::ServerStore;

impl ServerStore {
    pub fn compute_delta_catalog(
        &self,
        actor_id: Uuid,
        workspace_id: Uuid,
        last_seen_seq: u64,
        client_dirty: &[DirtyDocRef],
    ) -> Result<SyncWireMessage, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, workspace_id, actor_id)?;
        if !role.can_read() {
            return Err(ServerError::Forbidden("no read access".into()));
        }

        let server_seq = db::get_workspace_seq(&mut conn, &workspace_id.to_string())? as u64;
        let doc_rows = db::list_documents_after_seq(&mut conn, &workspace_id.to_string(), last_seen_seq as i64)?;
        let server_changed: Vec<DirtyDocRef> = doc_rows
            .into_iter()
            .map(|(id_str, et_str)| DirtyDocRef {
                document_id: Uuid::parse_str(&id_str).unwrap(),
                entity_type: EntityType::parse(&et_str).unwrap(),
            })
            .collect();

        let mut seen = BTreeSet::new();
        let mut active_documents = Vec::new();
        for item in server_changed.into_iter().chain(client_dirty.iter().cloned()) {
            if seen.insert(item.document_id) {
                active_documents.push(item);
            }
        }

        Ok(SyncWireMessage::ServerDeltaCatalog {
            workspace_id,
            server_workspace_seq: server_seq,
            active_documents,
        })
    }

    pub fn process_doc_sync_frame(
        &self,
        actor_id: Uuid,
        session: &mut PeerSyncSession,
        workspace_id: Uuid,
        document_id: Uuid,
        entity_type: EntityType,
        sync_message_b64: &str,
    ) -> Result<Vec<SyncWireMessage>, ServerError> {
        let mut conn = self.conn()?;
        let mut tx = TxGuard::new(&mut conn)?;
        let role = get_member_role_tx(&mut tx, workspace_id, actor_id)?;

        let existing_bytes = db::get_document(&mut tx, &document_id.to_string(), &workspace_id.to_string())?
            .map(|d| d.automerge_bytes);

        let mut doc = match existing_bytes {
            Some(b) => AutoCommit::load(&b).map_err(nyd_core::CoreError::from)?,
            None => AutoCommit::new(),
        };

        let changed = session.receive_sync_frame(
            workspace_id,
            document_id,
            entity_type,
            &mut doc,
            sync_message_b64,
            role.can_edit(),
        )?;

        let mut responses = Vec::new();
        let current_seq = if changed {
            let bytes = doc.save();
            let seq = persist_and_project_document(&mut tx, workspace_id, document_id, entity_type, &bytes)?;
            responses.push(SyncWireMessage::DocSyncAck {
                workspace_id,
                document_id,
                server_workspace_seq: seq,
            });
            seq
        } else {
            db::get_workspace_seq(&mut tx, &workspace_id.to_string())? as u64
        };

        tx.commit()?;

        if let Some(reply_frame) = session.generate_sync_frame(
            workspace_id,
            document_id,
            entity_type,
            &mut doc,
            Some(current_seq),
        ) {
            responses.push(reply_frame);
        }

        if changed {
            let event_type = match entity_type {
                EntityType::Task => "TASK_SYNCED",
                EntityType::Project => "PROJECT_SYNCED",
                _ => "DOC_SYNCED",
            };
            self.broadcast_workspace_event_debounced(GqlWorkspaceEvent {
                workspace_id: workspace_id.to_string(),
                event_type: event_type.into(),
                entity_id: Some(document_id.to_string()),
                current_seq: Some(current_seq),
                timestamp: Utc::now().to_rfc3339(),
            });
        }

        Ok(responses)
    }

    pub fn generate_server_sync_frame(
        &self,
        actor_id: Uuid,
        session: &mut PeerSyncSession,
        workspace_id: Uuid,
        document_id: Uuid,
        entity_type: EntityType,
    ) -> Result<Option<SyncWireMessage>, ServerError> {
        let mut conn = self.conn()?;
        let role = get_member_role_tx(&mut conn, workspace_id, actor_id)?;
        if !role.can_read() {
            return Err(ServerError::Forbidden("no read access".into()));
        }

        let doc_opt = db::get_document(&mut conn, &document_id.to_string(), &workspace_id.to_string())?;
        let (mut doc, seq) = match doc_opt {
            Some(d) => (
                AutoCommit::load(&d.automerge_bytes).map_err(nyd_core::CoreError::from)?,
                Some(d.last_workspace_seq as u64),
            ),
            None => (AutoCommit::new(), None),
        };

        Ok(session.generate_sync_frame(workspace_id, document_id, entity_type, &mut doc, seq))
    }

}
