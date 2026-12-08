//! `BuilderClient::init`: build a new root's index through the builder, in the default folder.

use super::BuilderClient;
use ::builder::InitAnswer;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `init_in` in the default index folder.
    pub fn init(&self, root: &str) -> Result<InitAnswer, WatchSyncError> {
        self.init_in(root, None)
    }
}
