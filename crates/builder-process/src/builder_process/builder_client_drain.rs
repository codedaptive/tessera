//! `BuilderClient::drain`: wait out a root's builder jobs.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;

impl BuilderClient {
    /// Return once no job of `root` runs or waits on the builder's queue, one that reads `root` as its seed source
    /// included; jobs of other roots are not waited for. Return at once when the builder is down: it runs no job.
    /// Never fails: any failure of the request is taken as the builder having exited, so a refusal of the root is
    /// not told apart from it. No timeout: a running index is waited for. A fence taken first refuses the root's
    /// hold opens and their retries and its cold builds, but sync and watch-sync jobs of a fenced root are still
    /// queued, and this waits for those too (4fdda779 client.ts:184-200).
    pub fn drain(&self, root: &str) {
        if !self.shared.lock().up {
            return;
        }
        let _ = client_rpc(&self.shared, |id| BuilderRequest::Drain { id, root: root.to_string() }, None);
    }
}
