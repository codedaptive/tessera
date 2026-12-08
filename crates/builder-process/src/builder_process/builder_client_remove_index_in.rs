//! `BuilderClient::remove_index_in`: let go of a root's hold in a folder and delete that index through the builder.

use super::client_key::client_key;
use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Forgets `root` in the index folder `folder` (None: the default folder) first, as `release_in` does (held,
    /// building and its freshness), so a restart does not take it again; then sends a `removeIndex` request for that
    /// folder and blocks until the builder answers or exits, with no timeout, since the builder waits out the hold's
    /// running job before it deletes the index folder. Answers the reply's `removed`: whether an index folder was
    /// deleted. Fails with the builder's failure, its message kept; `Failed` when the reply carries no `removed` flag,
    /// or when the builder is down past the up wait, exits or is stopped first. The root stays forgotten in that
    /// folder client-side whatever the answer.
    pub fn remove_index_in(&self, root: &str, folder: Option<&str>) -> Result<bool, WatchSyncError> {
        let key = client_key(root, folder);
        {
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.building.retain(|(k, _)| k != &key);
            state.fresh.remove(&key);
        }
        let request =
            |id| BuilderRequest::RemoveIndex { id, root: root.to_string(), folder: folder.map(str::to_string) };
        let result = client_rpc(&self.shared, request, None);
        // A freshness push the builder sent before its reply describes no hold now.
        self.shared.lock().fresh.remove(&key);
        result?
            .and_then(|result| result.get("removed").and_then(serde_json::Value::as_bool))
            .ok_or_else(|| WatchSyncError::Failed("the index builder's removeIndex reply is not a removed flag".into()))
    }
}
