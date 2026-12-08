//! `BuilderClient::remove_index`: let go of a root and delete its default-folder index through the builder.

use super::BuilderClient;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `remove_index_in` in the default index folder.
    pub fn remove_index(&self, root: &str) -> Result<bool, WatchSyncError> {
        self.remove_index_in(root, None)
    }
}
