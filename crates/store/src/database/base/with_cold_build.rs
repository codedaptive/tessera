//! `Store::with_cold_build`: run a cold build inside the Kit's bulk-write bracket.

use persistence_kit::{Storage, StorageError};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// Run `build` once inside `Storage::with_bulk_writes`, on a writer only (a reader gets `StoreError::ReadOnly`
    /// and `build` never runs). The Kit raises the WAL auto-checkpoint bound for the build, so its many commits fold
    /// into few checkpoints, then restores the bound and truncates the WAL to zero bytes, also when `build` fails.
    /// `build`'s value or its own error is returned; a bracket that fails to open or close returns `StoreError::Kit`.
    ///
    /// Call it outside any write transaction: the closing checkpoint fails inside the calling thread's own open
    /// transaction. The bracket holds its own handle on the connection, so after a commit fails inside it
    /// `Store::reconnect` cannot close that connection until the bracket ends: `build` stops at its first write error.
    pub fn with_cold_build<T>(
        &self,
        build: impl FnOnce(&Store) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.require_writer()?;
        let storage = self.storage();
        let mut build = Some(build);
        let mut outcome = None;
        let bracket = storage.with_bulk_writes(&mut || {
            let Some(build) = build.take() else {
                return Err(block_error("the build already ran"));
            };
            let result = build(self);
            let failed = result.is_err();
            outcome = Some(result);
            if failed {
                return Err(block_error("the build failed"));
            }
            Ok(())
        });
        drop(storage);
        match (bracket, outcome) {
            (_, Some(Err(err))) => Err(err),
            (Ok(()), Some(Ok(value))) => Ok(value),
            (Err(err), _) => Err(StoreError::Kit(err)),
            (Ok(()), None) => Err(StoreError::Kit(block_error("the bracket did not run the build"))),
        }
    }
}

/// A Kit error for `reason`. The block returns one to fail the bracket (the Kit closes it either way); when
/// `build` failed, `with_cold_build` returns `build`'s own error in its place.
fn block_error(reason: &str) -> StorageError {
    StorageError::BackendError {
        underlying: format!("with_cold_build: {reason}"),
    }
}
