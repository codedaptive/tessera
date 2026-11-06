use super::WatchSyncOptions;

#[test]
fn the_guard_is_on_for_windows_only_and_nothing_else_is_set() {
    let options = WatchSyncOptions::default();
    assert_eq!(options.metadata_guard, cfg!(windows));
    assert!(options.indexed_record.is_none() && options.on_synced.is_none() && options.on_sync_error.is_none());
}
