//! `BuilderClient::caught_up_in`: wait for a held root's first catch-up in a folder.

use super::client_key::client_key;
use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;

impl BuilderClient {
    /// The fork's `caughtUp`, for the hold of `root` in the index folder `folder` (None: the default folder): returns
    /// once the builder has run that hold's queued catch-up (ok or failed); at once when this client does not hold the
    /// root in that folder. A builder that is down or exits has nothing left to catch up: it returns then too.
    pub fn caught_up_in(&self, root: &str, folder: Option<&str>) {
        if !self.shared.lock().held.contains_key(&client_key(root, folder)) {
            return;
        }
        let request = |id| BuilderRequest::CaughtUp { id, root: root.to_string(), folder: folder.map(str::to_string) };
        let _ = client_rpc(&self.shared, request, None);
    }
}
