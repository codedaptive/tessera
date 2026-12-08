//! `BuilderClient::freshness`: the last watcher state the builder pushed for a root's default-folder hold.

use super::BuilderClient;
use ::builder::BuilderFreshness;

impl BuilderClient {
    /// `freshness_in` in the default index folder.
    pub fn freshness(&self, root: &str) -> Option<BuilderFreshness> {
        self.freshness_in(root, None)
    }
}
