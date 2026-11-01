//! `BuilderClient::release`: let go of a root.

use super::client_key::client_key;
use super::client_rpc::client_rpc;
use super::BuilderClient;
use crate::sync::BuilderRequest;

impl BuilderClient {
    /// Ask the builder to stop the root's watcher, close its index and free `writer.pid`. Wait for the reply at most
    /// `stop_wait`, so server shutdown does not wait indefinitely for an unanswered reply. A timeout does not confirm
    /// release of the slot. Forget the root first so a restart does not take it again. Return at once if down. Never fails.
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
        let _ = client_rpc(
            &self.shared,
            |id| BuilderRequest::Release { id, root: root.to_string() },
            Some(self.shared.options.timings.stop_wait),
        );
        // A freshness push the builder sent before its reply describes no hold now.
        self.shared.lock().fresh.remove(&key);
    }
}
