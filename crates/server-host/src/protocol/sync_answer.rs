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
///
/// A root the builder does not hold is to answer routed:false (ruling S-139), so the CLI syncs it in process.
/// That needs sync's typed not-held error, matched here and never by message text, once that error reaches
/// integration; until then such a root's failure arrives as `Failed` and answers as a named `Error` failure.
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
    }
}
