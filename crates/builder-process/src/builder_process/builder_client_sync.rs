//! `BuilderClient::sync`: sync a held root now.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// The fork's `sync`: a sync job at sync priority; how many files it added, changed or removed (0 when the reply
    /// carries no count). Fails with the builder's failure, the message kept: `NotHeld` when the builder does not hold
    /// the root (S-139), `LockUnavailable` when another writer holds it, `Failed` otherwise; and with `Failed` when the
    /// builder is down past the up wait or exits first.
    pub fn sync(&self, root: &str) -> Result<usize, WatchSyncError> {
        let result = client_rpc(&self.shared, |id| BuilderRequest::Sync { id, root: root.to_string() }, None)?;
        let changed = result.as_ref().and_then(|r| r.get("filesChanged")).and_then(serde_json::Value::as_u64);
        Ok(changed.map_or(0, |n| usize::try_from(n).unwrap_or(usize::MAX)))
    }
}
