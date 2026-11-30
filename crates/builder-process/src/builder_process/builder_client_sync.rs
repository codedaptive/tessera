//! `BuilderClient::sync`: sync a held root now.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// The fork's `sync`: a sync job at sync priority; how many files it added, changed or removed (0 when the reply
    /// carries no count, and 0 for a root another process owns, since that process syncs it). Fails with the
    /// builder's failure, the message kept: `NotHeld` when the builder does not hold the root (S-139); `Failed` when
    /// the root is released while the job waits or the queue refuses the job; the job's own failure otherwise
    /// (`LockUnavailable` for contention). Fails with `Failed` when the builder is down past the up wait, exits or is
    /// stopped first.
    pub fn sync(&self, root: &str) -> Result<usize, WatchSyncError> {
        let result = client_rpc(&self.shared, |id| BuilderRequest::Sync { id, root: root.to_string() }, None)?;
        let changed = result.as_ref().and_then(|r| r.get("filesChanged")).and_then(serde_json::Value::as_u64);
        Ok(changed.map_or(0, |n| usize::try_from(n).unwrap_or(usize::MAX)))
    }
}
