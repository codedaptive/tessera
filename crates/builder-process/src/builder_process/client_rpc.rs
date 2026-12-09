//! `client_rpc`: one request to the builder and its answer.

use std::time::Duration;

use super::client_rpc_with_progress::client_rpc_with_progress;
use super::client_shared::ClientShared;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

/// The fork's `rpc`: waits for the builder to be up (at most `up_wait`), writes the request `make` builds with the
/// next id as one JSON line on the builder's stdin, and waits for its answer: the reply's result, or the reply's
/// failure, "the index builder exited" when it exits first, "the index builder was stopped", or after `timeout` (when
/// given) a failure saying so. "the index builder is not running" when it did not come up in time. It is
/// `client_rpc_with_progress` taking no progress.
pub(super) fn client_rpc(
    shared: &ClientShared,
    make: impl FnOnce(u64) -> BuilderRequest,
    timeout: Option<Duration>,
) -> Result<Option<serde_json::Value>, WatchSyncError> {
    client_rpc_with_progress(shared, make, timeout, None)
}
