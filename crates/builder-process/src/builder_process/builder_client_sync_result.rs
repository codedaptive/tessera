//! `BuilderClient::sync_result`: sync a held root now and answer the whole sync result, in the default folder.

use super::BuilderClient;
use ::builder::SyncAnswer;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `sync_result_in` in the default index folder.
    pub fn sync_result(&self, root: &str) -> Result<Option<SyncAnswer>, WatchSyncError> {
        self.sync_result_in(root, None)
    }
}
