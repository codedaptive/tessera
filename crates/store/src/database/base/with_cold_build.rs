//! `Store::with_cold_build`: run a cold build inside the Kit's bulk-write bracket.

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

use persistence_kit::{Storage, StorageError};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// Run `build` once inside `Storage::with_bulk_writes`, on a writer only (a reader gets `StoreError::ReadOnly`
    /// and `build` never runs). The Kit raises the WAL auto-checkpoint bound for the build, so its many commits fold
    /// into few checkpoints, then restores the bound and runs its TRUNCATE checkpoint, also when `build` fails: the
    /// WAL ends at zero bytes unless another connection holds a read snapshot, which stops the checkpoint short with
    /// the call still `Ok` (as `Store::fold_wal`). `build`'s value or its own error is returned; a bracket that fails
    /// to open or close returns `StoreError::Kit`. A panic in `build` is caught inside the bracket so the Kit closes it
    /// (bound restored, TRUNCATE checkpoint run), then carries on unchanged once the bracket has ended.
    ///
    /// Call it outside any write transaction: the closing checkpoint fails inside the calling thread's own open
    /// transaction. A commit that fails inside the bracket makes `write_transaction` replace the store's connection
    /// (`Store::reconnect`); the bracket keeps its handle on the old connection and closes there, so any later write
    /// `build` makes runs on the new connection at the default auto-checkpoint. This method does not stop `build` after
    /// a write error: `build` decides, and an error it returns is returned as it is. The index build that runs inside
    /// it ends on a failed write during extraction, but after a failed resolve commit it carries on, reports the
    /// failure in its result, and makes its closing writes on the new connection, ignoring their errors.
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
            let result = catch_unwind(AssertUnwindSafe(|| build(self)));
            let failure = match &result {
                Ok(Ok(_)) => None,
                Ok(Err(_)) => Some("the build failed"),
                Err(_) => Some("the build panicked"),
            };
            outcome = Some(result);
            failure.map_or(Ok(()), |reason| Err(block_error(reason)))
        });
        drop(storage);
        match (bracket, outcome) {
            (_, Some(Err(payload))) => resume_unwind(payload),
            (_, Some(Ok(Err(err)))) => Err(err),
            (Ok(()), Some(Ok(Ok(value)))) => Ok(value),
            (Err(err), _) => Err(StoreError::Kit(err)),
            (Ok(()), None) => Err(StoreError::Kit(block_error("the bracket did not run the build"))),
        }
    }
}

/// A Kit error for `reason`. The block returns one to fail the bracket (the Kit closes it either way); when
/// `build` failed or panicked, `with_cold_build` returns `build`'s own error or resumes its panic in its place.
fn block_error(reason: &str) -> StorageError {
    StorageError::BackendError {
        underlying: format!("with_cold_build: {reason}"),
    }
}
