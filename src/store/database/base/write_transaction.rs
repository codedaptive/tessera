//! `Store::write_transaction`: one write transaction on the writer's connection, recovered after a failed commit.

use persistence_kit::RowStore;

use crate::store::database::base::in_transaction::in_transaction;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::search::bump_revision::bump_revision;

impl Store {
    /// Refuse a reader (`StoreError::ReadOnly`), then run `work` on the connection's rows in one transaction
    /// (`in_transaction`): all of it or, on an error, none of it. When `work` succeeds, the revision counter moves
    /// on in the same transaction (`bump_revision`), so `Store::revision` changes exactly when a write transaction
    /// commits; an error from `work` or the bump rolls both back. After a failed `COMMIT` the connection is
    /// replaced (`Store::reconnect`), which closes the transaction PersistenceKit leaves open, so the next write
    /// starts clean; the commit's error is returned either way. A reconnect that fails is not reported here. If
    /// the new connection could not be made, the store keeps the old one with its transaction open: the next
    /// write fails, and reads through the writer see that transaction's rows.
    pub(in crate::store::database) fn write_transaction<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.require_writer()?;
        let rows = self.rows();
        let mut commit_failed = false;
        let result = in_transaction(
            rows.as_ref(),
            || {
                let value = work(rows.as_ref())?;
                bump_revision(rows.as_ref())?;
                Ok(value)
            },
            || commit_failed = true,
        );
        drop(rows);
        if commit_failed {
            let _ = self.reconnect();
        }
        result
    }
}
