//! `classify_store_error`: whether a store error is another writer holding the index.

use persistence_kit::StorageError;

use super::WatchSyncError;
use crate::store::StoreError;

/// SQLite's own words for a lock another connection holds, as rusqlite renders `SQLITE_BUSY` and `SQLITE_LOCKED`.
const LOCK_TEXTS: [&str; 3] = ["database is locked", "database table is locked", "database is busy"];

/// Maps a sync's store error to the driver's two modes. Contention is what the store reports today when another
/// process holds SQLite's write lock past the writer's busy timeout (`open_writer`, 30 s): the Kit's
/// `StorageError::BackendError` with SQLite's text, which is all there is to tell it by until the store gives a
/// variant of its own. Every other error is a plain failure. The project writer lock (`writer.pid`, the server's)
/// is not something the store checks, so another process holding it does not surface here at all.
pub fn classify_store_error(error: &StoreError) -> WatchSyncError {
    let message = error.to_string();
    match error {
        StoreError::Kit(StorageError::BackendError { underlying })
            if LOCK_TEXTS.iter().any(|text| underlying.contains(text)) =>
        {
            WatchSyncError::LockUnavailable(message)
        }
        _ => WatchSyncError::Failed(message),
    }
}
