//! `BuilderClient::unfence`: end a root's rebuild lease.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;

impl BuilderClient {
    /// End the rebuild lease on `root`: return once the builder released its locks, after the lease's queued and
    /// running jobs settled. Return at once when the builder is down: its locks went with it. Never fails: any
    /// failure of the request is taken as the builder having exited. No timeout: a running index is waited for
    /// (4fdda779 client.ts:202-214).
    pub fn unfence(&self, root: &str) {
        if !self.shared.lock().up {
            return;
        }
        let _ = client_rpc(&self.shared, |id| BuilderRequest::Unfence { id, root: root.to_string() }, None);
    }
}
