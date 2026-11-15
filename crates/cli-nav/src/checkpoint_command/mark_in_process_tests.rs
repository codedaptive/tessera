use super::{fresh_sync_failure::FreshSyncFailure, mark_in_process::mark_in_process};
use std::cell::Cell;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn zut_the_flag_is_set_before_the_in_process_sync_runs() {
    let ran = AtomicBool::new(false);
    let seen = Cell::new(None);
    let root = Path::new("/project/root");
    let result = mark_in_process(&ran, &|received| {
        assert_eq!(received, root);
        seen.set(Some(ran.load(Ordering::SeqCst)));
        Ok(())
    }, root);
    assert_eq!(result, Ok(()));
    assert_eq!(seen.get(), Some(true));
}

#[test]
fn zut_a_failed_in_process_sync_still_leaves_the_flag_set() {
    let ran = AtomicBool::new(false);
    let result = mark_in_process(&ran, &|_| Err(FreshSyncFailure::LockContended), Path::new("/project/root"));
    assert_eq!(result, Err(FreshSyncFailure::LockContended));
    assert!(ran.load(Ordering::SeqCst));
}
