//! `BuilderClient::fence`: take a rebuild lease through the builder.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use crate::sync::{BuilderRequest, FenceKind, WatchSyncError};

impl BuilderClient {
    /// Take the root's rebuild lease, keeping the builder's refusal message. Index leases omit `kind` on the
    /// wire; release leases send `"release"`. Wait for the reply without a timeout (4fdda779 client.ts:175-183).
    pub fn fence(&self, root: &str, kind: FenceKind) -> Result<(), WatchSyncError> {
        client_rpc(
            &self.shared,
            |id| BuilderRequest::Fence {
                id,
                root: root.to_string(),
                kind: match kind {
                    FenceKind::Index => None,
                    FenceKind::Release => Some(serde_json::json!("release")),
                },
            },
            None,
        )
        .map(|_| ())
    }
}
