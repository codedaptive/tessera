//! `BuilderClient::drain`: wait for the root's builder jobs.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use crate::sync::BuilderRequest;

impl BuilderClient {
    /// Wait until no queued or running job names the root, including as a seed source. Return at once when the
    /// builder is down; otherwise wait without a reply timeout and ignore failures (4fdda779 client.ts:185-199).
    pub fn drain(&self, root: &str) {
        if !self.shared.lock().up {
            return;
        }
        let _ = client_rpc(&self.shared, |id| BuilderRequest::Drain { id, root: root.to_string() }, None);
    }
}
