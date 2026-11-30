//! `BuilderClient::sync_paths`: sync named paths of a held root now.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, PathsSync};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Sends a `syncPaths` request for `paths` under `root` and blocks until the builder answers or exits, with no
    /// timeout, as `sync` does. Answers the reply's result as a `PathsSync`; fails with `Failed` saying the reply is
    /// not a paths-sync answer when it has no result or another one. Every other failure is `client_rpc`'s: the
    /// builder's failure with its kind and message kept (`NotHeld`, `LockUnavailable`, `Failed`), or `Failed` when the
    /// builder is down past the up wait, exits or is stopped first.
    pub fn sync_paths(&self, root: &str, paths: &[String]) -> Result<PathsSync, WatchSyncError> {
        let request = |id| BuilderRequest::SyncPaths { id, root: root.to_string(), paths: paths.to_vec() };
        client_rpc(&self.shared, request, None)?.and_then(|value| serde_json::from_value(value).ok()).ok_or_else(|| {
            WatchSyncError::Failed("the index builder's syncPaths reply is not a paths-sync answer".into())
        })
    }
}
