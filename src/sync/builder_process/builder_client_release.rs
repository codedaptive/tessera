//! `BuilderClient::release`: let go of a root.

use super::client_key::client_key;
use super::client_rpc::client_rpc;
use super::BuilderClient;
use crate::sync::BuilderRequest;

impl BuilderClient {
    /// The fork's `release`: the builder stops the root's watcher, closes its index and frees `writer.pid`; returns
    /// after, so a CLI can take the slot. The root is forgotten first, so a builder that restarts meanwhile does not
    /// take it again; a builder that is down holds nothing, so this returns at once then. Never fails.
    pub fn release(&self, root: &str) {
        let key = client_key(root);
        let up = {
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.building.retain(|(k, _)| k != &key);
            state.fresh.remove(&key);
            state.up
        };
        if !up {
            return;
        }
        let _ = client_rpc(&self.shared, |id| BuilderRequest::Release { id, root: root.to_string() }, None);
        // A freshness push the builder sent before its reply describes no hold now.
        self.shared.lock().fresh.remove(&key);
    }
}
