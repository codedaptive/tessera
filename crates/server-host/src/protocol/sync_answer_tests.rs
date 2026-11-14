use super::sync_answer::sync_answer;
use ::server_core::protocol::ErrorCode;
use ::watch_sync::WatchSyncError;
use serde_json::json;

#[test]
fn zut_not_held_is_not_routed_regardless_of_message() {
    for message in ["root is absent", "held by another writer"] {
        assert_eq!(
            sync_answer(Some(Err(WatchSyncError::NotHeld(message.into())))),
            Ok(json!({"routed": false, "reason": "the index builder does not hold the root"}))
        );
    }
}

#[test]
fn unavailable_builder_is_not_routed() {
    assert_eq!(sync_answer(None), Ok(json!({"routed":false,"reason":"the index builder is not running"})));
}

#[test]
fn successful_sync_reports_changed_files() {
    assert_eq!(sync_answer(Some(Ok(3))), Ok(json!({"routed":true,"result":{"filesChanged":3}})));
}

#[test]
fn zero_changes_is_still_routed() {
    assert_eq!(sync_answer(Some(Ok(0))), Ok(json!({"routed":true,"result":{"filesChanged":0}})));
}

#[test]
fn lock_unavailable_is_a_named_internal_error() {
    assert_eq!(sync_answer(Some(Err(WatchSyncError::LockUnavailable("held".into())))), Err((ErrorCode::InternalError, "held".into(), Some("LockUnavailableError"))));
}

#[test]
fn failed_sync_is_a_named_internal_error() {
    assert_eq!(sync_answer(Some(Err(WatchSyncError::Failed("boom".into())))), Err((ErrorCode::InternalError, "boom".into(), Some("Error"))));
}
