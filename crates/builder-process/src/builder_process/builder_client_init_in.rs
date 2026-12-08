//! `BuilderClient::init_in`: build a new root's index in a folder through the builder.

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, InitAnswer};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Sends an `init` request for `root` in the index folder `folder` (None: the default folder) and blocks until
    /// the builder answers or exits, with no timeout, since the answer comes after a whole cold build. Answers the
    /// reply's `InitAnswer`: `AlreadyInitialized` when the root had an index in that folder, `Built` with the build's
    /// counts otherwise (a build that did not succeed is still `Built`). Fails with the builder's failure, its message
    /// kept; `Failed` when the reply carries no `InitAnswer`, or when the builder is down past the up wait, exits or is
    /// stopped first.
    pub fn init_in(&self, root: &str, folder: Option<&str>) -> Result<InitAnswer, WatchSyncError> {
        let request = |id| BuilderRequest::Init { id, root: root.to_string(), folder: folder.map(str::to_string) };
        client_rpc(&self.shared, request, None)?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's init reply is not an init answer".into()))
    }
}
