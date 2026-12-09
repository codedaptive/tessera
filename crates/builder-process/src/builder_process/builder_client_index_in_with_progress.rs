//! `BuilderClient::index_in_with_progress`: rebuild an initialized root's index in a folder through the builder, with
//! the rebuild's progress.

use super::client_key::client_key;
use super::client_rpc_with_progress::client_rpc_with_progress;
use super::BuilderClient;
use ::builder::{BuildAnswer, BuilderRequest};
use ::index::IndexProgress;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// `index_in` (its forgetting of the hold before and after, its request, its wait with no timeout and its
    /// answers), handing `progress` the rebuild's progress reports (phase changes, thinned per-file progress, scan
    /// counts and pulses) in order on the calling thread, all of them before the call returns. A call joined to a
    /// rebuild of that root already under way gets the reports from then on.
    pub fn index_in_with_progress(
        &self,
        root: &str,
        folder: Option<&str>,
        quiet: bool,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Result<BuildAnswer, WatchSyncError> {
        let key = client_key(root, folder);
        {
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.building.retain(|(k, _)| k != &key);
            state.fresh.remove(&key);
        }
        let request =
            |id| BuilderRequest::Index { id, root: root.to_string(), folder: folder.map(str::to_string), quiet };
        let result = client_rpc_with_progress(&self.shared, request, None, Some(progress));
        // A freshness push the builder sent before its reply describes no hold now.
        self.shared.lock().fresh.remove(&key);
        result?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's index reply is not a build answer".into()))
    }
}
