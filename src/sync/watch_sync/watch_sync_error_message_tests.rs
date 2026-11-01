use super::WatchSyncError;

#[test]
fn either_mode_gives_its_message() {
    assert_eq!(WatchSyncError::LockUnavailable("held".into()).message(), "held");
    assert_eq!(WatchSyncError::Failed("boom".into()).message(), "boom");
}
