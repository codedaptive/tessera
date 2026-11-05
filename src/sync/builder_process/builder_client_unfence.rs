//! `BuilderClient::unfence`: end the root's rebuild lease.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use crate::sync::BuilderRequest;

impl BuilderClient {
    /// Ask the builder to release the lease's locks after its jobs settle. Return at once when the builder is
    /// down; otherwise wait without a reply timeout and ignore failures (4fdda779 client.ts:201-211).
    pub fn unfence(&self, root: &str) {
        if !self.shared.lock().up {
            return;
        }
        let _ = client_rpc(&self.shared, |id| BuilderRequest::Unfence { id, root: root.to_string() }, None);
    }
}
