//! `BuilderClient::sync_paths_in`: sync named paths of a held root's index in a folder now.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, PathsSync};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Sends a `syncPaths` request for `paths` under `root` in the index folder `folder` (None: the default folder) and
    /// blocks until the builder answers or exits, with no timeout, as `sync_result_in` does. Answers the reply's result
    /// as a `PathsSync`; fails with `Failed` saying the reply is not a paths-sync answer when it has no result or
    /// another one. Every other failure is `client_rpc`'s: the builder's failure with its kind and message kept
    /// (`NotHeld`, `LockUnavailable`, `Failed`), or `Failed` when the builder is down past the up wait, exits or is
    /// stopped first.
    pub fn sync_paths_in(&self, root: &str, paths: &[String], folder: Option<&str>) -> Result<PathsSync, WatchSyncError> {
        let request = |id| BuilderRequest::SyncPaths {
            id,
            root: root.to_string(),
            paths: paths.to_vec(),
            folder: folder.map(str::to_string),
        };
        client_rpc(&self.shared, request, None)?.and_then(|value| serde_json::from_value(value).ok()).ok_or_else(|| {
            WatchSyncError::Failed("the index builder's syncPaths reply is not a paths-sync answer".into())
        })
    }
}
