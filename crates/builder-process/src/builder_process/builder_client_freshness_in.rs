//! `BuilderClient::freshness_in`: the last watcher state the builder pushed for a root's hold in a folder.

use super::client_key::client_key;
use super::BuilderClient;
use ::builder::BuilderFreshness;

impl BuilderClient {
    /// The fork's `freshness`, for the hold of `root` in the index folder `folder` (None: the default folder): the
    /// last `freshness` push for that root and folder, read from memory; `None` when there is none (not held,
    /// released, or the builder restarted and has not pushed yet).
    pub fn freshness_in(&self, root: &str, folder: Option<&str>) -> Option<BuilderFreshness> {
        self.shared.lock().fresh.get(&client_key(root, folder)).cloned()
    }
}
