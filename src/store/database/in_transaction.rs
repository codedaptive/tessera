//! `in_transaction`: run writes as one transaction.

use persistence_kit::RowStore;

use super::store_error::StoreError;

/// Run `work` between `begin_transaction` (SQLite's `BEGIN IMMEDIATE`, which takes the write lock up front) and
/// `commit_transaction`. An error from `work` rolls everything back and is returned; the Kit's rollback reports no
/// error of its own. A failed commit is returned too; PersistenceKit may then leave SQLite's transaction open with
/// nothing to roll it back (`nest_commit` lowers its depth before `COMMIT`; question Q6 in the design note).
pub(super) fn in_transaction<T>(
    rows: &dyn RowStore,
    work: impl FnOnce() -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    rows.begin_transaction().map_err(StoreError::Kit)?;
    match work() {
        Ok(value) => {
            rows.commit_transaction().map_err(StoreError::Kit)?;
            Ok(value)
        }
        Err(err) => {
            let _ = rows.rollback_transaction();
            Err(err)
        }
    }
}
