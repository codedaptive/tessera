//! `BuilderClient::clean_up_queue`: ask the builder to clean up its queue.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Request the builder's queue cleanup seam, also used by the maintenance window's first step. The seam is a
    /// no-op because QueueKit's `purge_completed` is not wired in yet (moot #8741).
    /// Returns the number of removed rows; fails if the builder cannot answer or the reply has no valid count.
    /// `ensure_timeout` bounds the reply wait once the request is written, not the up wait before it.
    pub fn clean_up_queue(&self) -> Result<usize, WatchSyncError> {
        let result = client_rpc(
            &self.shared,
            |id| BuilderRequest::CleanUpQueue { id },
            Some(self.shared.options.timings.ensure_timeout),
        )?;
        result
            .as_ref()
            .and_then(|reply| reply.get("removed"))
            .and_then(serde_json::Value::as_u64)
            .and_then(|removed| usize::try_from(removed).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's clean-up reply has no removed count".into()))
    }
}
