//! `sync_answer`: the `codegraph/indexWrite` sync answer for what the builder's `sync` returned.

use ::builder::SyncAnswer;
use ::server_core::protocol::ErrorCode;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};

/// The `result` of a routed sync, or the error to reply with (code, message, the `errorName` for `data`), for
/// `ProjectBuilder::sync`'s answer. This is the one place that decides what a sync outcome means to the CLI.
/// - None (the builder cannot help, e.g. stopped): `{"routed": false, "reason": "the index builder is not
///   running"}`; the CLI then syncs in process.
/// - `Ok(Some(sync))`: `{"routed": true, "result": {"filesChanged": n, "sync": sync}}`, `n` the files the sync
///   added, modified or removed (as the builder counts its own `filesChanged`), `sync` the whole result.
/// - `Ok(None)` (another writer process owns the root and syncs it): `{"routed": true, "result": {"filesChanged":
///   0}}` with no `sync`; the CLI then syncs in process (`request_project_sync` answers it as not routed).
/// - `LockUnavailable(m)`: internal error `m` named `LockUnavailableError`; the CLI prints `m` as its error.
/// - `Failed(m)`: internal error `m` named `Error`.
/// - `NotHeld(_)` (the builder holds no handle on the root): `{"routed": false, "reason": "the index builder
///   does not hold the root"}`, so the CLI syncs the root in process. This function is where that decision is
///   made; it matches the variant, never the message text.
pub(super) fn sync_answer(
    outcome: Option<Result<Option<SyncAnswer>, WatchSyncError>>,
) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
    match outcome {
        None => Ok(json!({"routed": false, "reason": "the index builder is not running"})),
        Some(Ok(Some(sync))) => Ok(json!({"routed": true, "result": {
            "filesChanged": sync.added.len() + sync.modified.len() + sync.removed.len(),
            "sync": sync,
        }})),
        Some(Ok(None)) => Ok(json!({"routed": true, "result": {"filesChanged": 0}})),
        Some(Err(WatchSyncError::LockUnavailable(message))) => {
            Err((ErrorCode::InternalError, message, Some("LockUnavailableError")))
        }
        Some(Err(WatchSyncError::Failed(message))) => Err((ErrorCode::InternalError, message, Some("Error"))),
        Some(Err(WatchSyncError::NotHeld(_))) => {
            Ok(json!({"routed": false, "reason": "the index builder does not hold the root"}))
        }
    }
}
