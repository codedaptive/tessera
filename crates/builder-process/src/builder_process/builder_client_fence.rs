//! `BuilderClient::fence`: take a root's rebuild lease through the builder.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, FenceKind};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Take the rebuild lease of `root`: `Index` for an index rebuild run through the server, `Release` for an
    /// uninit's fence. Under either, the builder opens no hold of the root and starts no cold build of it; its sync
    /// and watch-sync jobs are still queued (`drain` waits for them). The builder keeps its `rebuild.pid` until
    /// `unfence`. An `Index` fence sends no `kind` on the wire; a `Release` fence sends `"release"`. Fails with the
    /// builder's refusal, its message kept, when a rebuild already holds the root. No timeout (4fdda779
    /// client.ts:174-182).
    pub fn fence(&self, root: &str, kind: FenceKind) -> Result<(), WatchSyncError> {
        let kind = match kind {
            FenceKind::Index => None,
            FenceKind::Release => Some(serde_json::Value::from("release")),
        };
        client_rpc(&self.shared, |id| BuilderRequest::Fence { id, root: root.to_string(), kind }, None).map(|_| ())
    }
}
