//! `BuilderClient::sync`: sync a held root now, in the default folder.

use super::BuilderClient;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `sync_in` in the default index folder.
    pub fn sync(&self, root: &str) -> Result<usize, WatchSyncError> {
        self.sync_in(root, None)
    }
}
