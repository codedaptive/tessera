//! `BuilderClient::sync_in`: sync a held root's index in a folder now.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// The fork's `sync`, for the hold of `root` in the index folder `folder` (None: the default folder): a sync job
    /// at sync priority; how many files it added, changed or removed (0 when the reply carries no count, and 0 for a
    /// root another process owns, since that process syncs it). Fails with the builder's failure, the message kept:
    /// `NotHeld` when the builder does not hold the root in that folder; `Failed` when the root is released while the
    /// job waits or the queue refuses the job; the job's own failure otherwise (`LockUnavailable` for contention).
    /// Fails with `Failed` when the builder is down past the up wait, exits or is stopped first.
    pub fn sync_in(&self, root: &str, folder: Option<&str>) -> Result<usize, WatchSyncError> {
        let request = |id| BuilderRequest::Sync { id, root: root.to_string(), folder: folder.map(str::to_string) };
        let result = client_rpc(&self.shared, request, None)?;
        let changed = result.as_ref().and_then(|r| r.get("filesChanged")).and_then(serde_json::Value::as_u64);
        Ok(changed.map_or(0, |n| usize::try_from(n).unwrap_or(usize::MAX)))
    }
}
