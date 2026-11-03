//! `in_transaction`: run writes as one transaction.

use persistence_kit::RowStore;

use crate::store::database::base::store_error::StoreError;

/// Run `work` between `begin_transaction` (SQLite's `BEGIN IMMEDIATE`, which takes the write lock up front) and
/// `commit_transaction`. An error from `work` rolls everything back and is returned; the Kit's rollback reports no
/// error of its own. A failed commit calls `on_failed_commit` and is returned: PersistenceKit then leaves SQLite's
/// transaction open with nothing in the Kit able to roll it back (`nest_commit` lowers its depth before `COMMIT`;
/// issue 4 in `docs/MOOT-KIT-ISSUES.md`), so the caller must close the connection (`Store::write_transaction`).
pub(in crate::store::database) fn in_transaction<T>(
    rows: &dyn RowStore,
    work: impl FnOnce() -> Result<T, StoreError>,
    on_failed_commit: impl FnOnce(),
) -> Result<T, StoreError> {
    rows.begin_transaction().map_err(StoreError::Kit)?;
    match work() {
        Ok(value) => match rows.commit_transaction() {
            Ok(()) => Ok(value),
            Err(err) => {
                on_failed_commit();
                Err(StoreError::Kit(err))
            }
        },
        Err(err) => {
            let _ = rows.rollback_transaction();
            Err(err)
        }
    }
}
