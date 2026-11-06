//! `BuilderClient::freshness`: the last watcher state the builder pushed for a root.

use super::client_key::client_key;
use super::BuilderClient;
use crate::sync::BuilderFreshness;

impl BuilderClient {
    /// The fork's `freshness`: the last `freshness` push for `root`, read from memory; `None` when there is none (not
    /// held, released, or the builder restarted and has not pushed yet).
    pub fn freshness(&self, root: &str) -> Option<BuilderFreshness> {
        self.shared.lock().fresh.get(&client_key(root)).cloned()
    }
}
