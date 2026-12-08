//! `BuilderClient::register`: register a root over a base through the builder, in the default folder.

use super::BuilderClient;
use ::builder::registry::{ProjectKind, RegisteredProject};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `register_in` in the default index folder.
    pub fn register(&self, root: &str, base: &str, kind: ProjectKind) -> Result<RegisteredProject, WatchSyncError> {
        self.register_in(root, base, kind, None)
    }
}
