//! `BuilderClient::catch_up_layer`: have the builder catch a held root up, waiting a bounded time, in the default
//! folder.

use std::time::Duration;

use super::BuilderClient;
use ::builder::CatchUpOutcome;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `catch_up_layer_in` in the default index folder.
    pub fn catch_up_layer(&self, root: &str, timeout: Duration) -> Result<CatchUpOutcome, WatchSyncError> {
        self.catch_up_layer_in(root, timeout, None)
    }
}
