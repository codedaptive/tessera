//! `in_transaction`: run writes as one transaction.

use persistence_kit::{IsolationLevel, Storage, StorageError};

use crate::database::base::store_error::StoreError;

/// Run `work` inside one `Storage::transaction` (SQLite's `BEGIN IMMEDIATE`, which takes the write lock up front).
/// `work` writes through the caller's own row handle on the same storage and thread, and the Kit runs every such
/// write inside the transaction. `work`'s value is returned once the transaction commits. An error from `work`
/// rolls everything back and is returned unchanged. A transaction that fails before `work` runs is returned as
/// `StoreError::Kit`. A failed `COMMIT` calls `on_failed_commit` and is returned as `StoreError::Kit`: PersistenceKit
/// v1.1.0 leaves SQLite's transaction open after a failed `COMMIT` with nothing in the Kit able to roll it back
/// (issue 4 in `docs/MOOT-KIT-ISSUES.md`; a later Kit rolls it back itself), so the caller closes the connection
/// either way (`Store::write_transaction`).
pub(in crate::database) fn in_transaction<T>(
    storage: &dyn Storage,
    work: impl FnOnce() -> Result<T, StoreError>,
    on_failed_commit: impl FnOnce(),
) -> Result<T, StoreError> {
    let mut work = Some(work);
    let mut outcome = None;
    let transaction = storage.transaction(IsolationLevel::Serializable, &mut |_tx| {
        let Some(work) = work.take() else {
            return Err(block_error("the work already ran"));
        };
        let result = work();
        let failed = result.is_err();
        outcome = Some(result);
        if failed {
            return Err(block_error("the work failed; rolled back"));
        }
        Ok(())
    });
    match (transaction, outcome) {
        (_, Some(Err(err))) => Err(err),
        (Ok(()), Some(Ok(value))) => Ok(value),
        (Err(err), Some(Ok(_))) => {
            on_failed_commit();
            Err(StoreError::Kit(err))
        }
        (Err(err), None) => Err(StoreError::Kit(err)),
        (Ok(()), None) => Err(StoreError::Kit(block_error("the transaction did not run the work"))),
    }
}

/// A Kit error for `reason`. The block returns one to make the Kit roll back; when `work` failed, `in_transaction`
/// returns `work`'s own error in its place.
fn block_error(reason: &str) -> StorageError {
    StorageError::BackendError {
        underlying: format!("in_transaction: {reason}"),
    }
}
