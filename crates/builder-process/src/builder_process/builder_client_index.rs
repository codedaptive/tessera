//! `BuilderClient::index`: rebuild an initialized root's index through the builder, in the default folder.

use super::BuilderClient;
use ::builder::BuildAnswer;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `index_in` in the default index folder, `quiet` passed on.
    pub fn index(&self, root: &str, quiet: bool) -> Result<BuildAnswer, WatchSyncError> {
        self.index_in(root, None, quiet)
    }
}
