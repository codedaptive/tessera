use persistence_kit::StorageError;

use super::{classify_store_error, WatchSyncError};
use crate::store::StoreError;

fn backend(text: &str) -> StoreError {
    StoreError::Kit(StorageError::BackendError { underlying: text.into() })
}

#[test]
fn sqlites_busy_and_locked_are_contention() {
    for text in ["database is locked", "database table is locked", "database is busy"] {
        let classified = classify_store_error(&backend(text));
        assert!(matches!(&classified, WatchSyncError::LockUnavailable(m) if m.contains(text)), "{text}: {classified:?}");
    }
}

#[test]
fn every_other_error_is_a_failure() {
    assert!(matches!(classify_store_error(&backend("disk I/O error")), WatchSyncError::Failed(_)));
    assert!(matches!(classify_store_error(&StoreError::ReadOnly), WatchSyncError::Failed(_)));
}
