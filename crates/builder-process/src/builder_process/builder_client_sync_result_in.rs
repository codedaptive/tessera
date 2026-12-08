//! `BuilderClient::sync_result_in`: sync a held root's index in a folder now and answer the whole sync result.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, SyncAnswer};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Sends a `sync` request for `root` in the index folder `folder` (None: the default folder) and blocks until the
    /// builder answers or exits, with no timeout, as `sync_in` does. Answers the reply's `sync` object: `Some` for a
    /// sync that ran, `None` when the reply has no `sync`, since another process owns the root and syncs it. Fails as
    /// `sync_in` does with the builder's failure, its message kept (`NotHeld` when the builder does not hold the root
    /// in that folder, `LockUnavailable` for contention); `Failed` when the reply carries no result object or a `sync`
    /// that is not a `SyncAnswer`, or when the builder is down past the up wait, exits or is stopped first.
    pub fn sync_result_in(&self, root: &str, folder: Option<&str>) -> Result<Option<SyncAnswer>, WatchSyncError> {
        let not_a_sync = || WatchSyncError::Failed("the index builder's sync reply is not a sync result".into());
        let request = |id| BuilderRequest::Sync { id, root: root.to_string(), folder: folder.map(str::to_string) };
        let result = client_rpc(&self.shared, request, None)?;
        match result.as_ref().and_then(serde_json::Value::as_object).ok_or_else(not_a_sync)?.get("sync") {
            None => Ok(None),
            Some(sync) => serde_json::from_value(sync.clone()).map(Some).map_err(|_| not_a_sync()),
        }
    }
}
