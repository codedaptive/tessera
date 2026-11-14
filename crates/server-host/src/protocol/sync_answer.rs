//! `sync_answer`: the `codegraph/indexWrite` sync answer for what the builder's `sync` returned.

use ::server_core::protocol::ErrorCode;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};

/// The `result` of a routed sync, or the error to reply with (code, message, the `errorName` for `data`), for
/// `ProjectBuilder::sync`'s answer. This is the one place that decides what a sync outcome means to the CLI.
/// - None (the builder cannot help, e.g. stopped): `{"routed": false, "reason": "the index builder is not
///   running"}`; the CLI then syncs in process.
/// - `Ok(n)`: `{"routed": true, "result": {"filesChanged": n}}`. `Ok(0)` also comes back for a root another
///   writer process holds (that process syncs it); it passes through as routed:true, so the CLI does not sync.
/// - `LockUnavailable(m)`: internal error `m` named `LockUnavailableError`; the CLI treats it as contention.
/// - `Failed(m)`: internal error `m` named `Error`.
/// - `NotHeld(_)` (the builder holds no handle on the root): `{"routed": false, "reason": "the index builder
///   does not hold the root"}`, so the CLI syncs the root in process. This function is where that decision is
///   made (ruling S-139); it matches the variant, never the message text.
pub(super) fn sync_answer(
    outcome: Option<Result<usize, WatchSyncError>>,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    match outcome {
        None => Ok(json!({"routed": false, "reason": "the index builder is not running"})),
        Some(Ok(files_changed)) => Ok(json!({"routed": true, "result": {"filesChanged": files_changed}})),
        Some(Err(WatchSyncError::LockUnavailable(message))) => {
            Err((ErrorCode::InternalError, message, Some("LockUnavailableError")))
        }
        Some(Err(WatchSyncError::Failed(message))) => Err((ErrorCode::InternalError, message, Some("Error"))),
        Some(Err(WatchSyncError::NotHeld(_))) => {
            Ok(json!({"routed": false, "reason": "the index builder does not hold the root"}))
        }
    }
}
