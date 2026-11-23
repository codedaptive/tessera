//! `Store::fold_wal`: fold the WAL into the database through the Kit's bulk-write bracket on an empty block.

use persistence_kit::Storage;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// Fold the WAL into the database and truncate it to zero bytes, on a writer only (a reader gets
    /// `StoreError::ReadOnly`). It runs `Storage::with_bulk_writes` on an empty block, so the bracket's close does
    /// the fold and leaves the resting auto-checkpoint in force. Inside an open bulk bracket (`Store::with_cold_build`)
    /// it does nothing, and that bracket's close folds. A bracket that fails to open or close returns
    /// `StoreError::Kit`.
    ///
    /// A connection holding a read transaction makes the checkpoint stop short after the writer's busy timeout, and
    /// it still returns `Ok`: check `Store::wal_size_bytes` for the result. Store readers (`Store::open_reader`) hold
    /// no read transaction between calls, so a caller can fold at any point where none of its readers is mid-call.
    /// Call it outside any write transaction.
    pub fn fold_wal(&self) -> Result<(), StoreError> {
        self.require_writer()?;
        let storage = self.storage();
        let result = storage.with_bulk_writes(&mut || Ok(()));
        drop(storage);
        result.map_err(StoreError::Kit)
    }
}
