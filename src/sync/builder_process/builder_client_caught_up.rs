//! `BuilderClient::caught_up`: wait for a held root's first catch-up.

use super::client_key::client_key;
use super::client_rpc::client_rpc;
use super::BuilderClient;
use crate::sync::BuilderRequest;

impl BuilderClient {
    /// The fork's `caughtUp`: returns once the builder has run the root's queued catch-up (ok or failed); at once when
    /// this client does not hold the root. A builder that is down or exits has nothing left to catch up: it returns
    /// then too.
    pub fn caught_up(&self, root: &str) {
        if !self.shared.lock().held.contains_key(&client_key(root)) {
            return;
        }
        let _ = client_rpc(&self.shared, |id| BuilderRequest::CaughtUp { id, root: root.to_string() }, None);
    }
}
