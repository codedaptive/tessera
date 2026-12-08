//! `BuilderClient::sync_paths`: sync named paths of a held root now, in the default folder.

use super::BuilderClient;
use ::builder::PathsSync;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `sync_paths_in` in the default index folder.
    pub fn sync_paths(&self, root: &str, paths: &[String]) -> Result<PathsSync, WatchSyncError> {
        self.sync_paths_in(root, paths, None)
    }
}
