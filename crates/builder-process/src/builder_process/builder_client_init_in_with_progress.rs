//! `BuilderClient::init_in_with_progress`: build a new root's index in a folder through the builder, with the build's
//! progress.

use super::client_rpc_with_progress::client_rpc_with_progress;
use super::BuilderClient;
use ::builder::{BuilderRequest, InitAnswer};
use ::index::IndexProgress;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `init_in` (its request, its wait with no timeout and its answers), handing `progress` the build's progress
    /// reports (phase changes, thinned per-file progress, scan counts and pulses) in order on the calling thread, all
    /// of them before the call returns. A root that already had an index in that folder gets none; a call joined to
    /// a build of that root already under way gets the reports from then on.
    pub fn init_in_with_progress(
        &self,
        root: &str,
        folder: Option<&str>,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Result<InitAnswer, WatchSyncError> {
        let request = |id| BuilderRequest::Init { id, root: root.to_string(), folder: folder.map(str::to_string) };
        client_rpc_with_progress(&self.shared, request, None, Some(progress))?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's init reply is not an init answer".into()))
    }
}
