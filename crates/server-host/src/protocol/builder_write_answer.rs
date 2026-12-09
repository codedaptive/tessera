//! `builder_write_answer`: the `codegraph/indexWrite` answer for an `init`, `index` or `uninit` the builder did.

use ::server_core::protocol::ErrorCode;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};

/// The `result` of a routed `init`, `index` or `uninit`, or the error to reply with (code, message, the
/// `errorName` for `data`), for what the builder answered:
/// - None (the builder cannot help, e.g. stopped): `{"routed": false, "reason": "the index builder is not
///   running"}`.
/// - `Ok(v)`: `{"routed": true, "result": v}`.
/// - `LockUnavailable(m)`: internal error `m` named `LockUnavailableError`.
/// - `Failed(m)`: internal error `m` named `Error`.
/// - `NotHeld(_)`: `{"routed": false, "reason": "the index builder does not hold the root"}`.
pub(super) fn builder_write_answer<T: serde::Serialize>(
    outcome: Option<Result<T, WatchSyncError>>,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    match outcome {
        None => Ok(json!({"routed": false, "reason": "the index builder is not running"})),
        Some(Ok(value)) => Ok(json!({"routed": true, "result": value})),
        Some(Err(WatchSyncError::LockUnavailable(message))) => {
            Err((ErrorCode::InternalError, message, Some("LockUnavailableError")))
        }
        Some(Err(WatchSyncError::Failed(message))) => Err((ErrorCode::InternalError, message, Some("Error"))),
        Some(Err(WatchSyncError::NotHeld(_))) => {
            Ok(json!({"routed": false, "reason": "the index builder does not hold the root"}))
        }
    }
}
