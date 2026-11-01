//! `Store::write_transaction`: one write transaction on the writer's connection, recovered after a failed commit.

use persistence_kit::RowStore;

use super::in_transaction::in_transaction;
use super::store::Store;
use super::store_error::StoreError;

impl Store {
    /// Refuse a reader (`StoreError::ReadOnly`), then run `work` on the connection's rows in one transaction
    /// (`in_transaction`): all of it or, on an error, none of it. After a failed `COMMIT` the connection is
    /// replaced (`Store::reconnect`), which closes the transaction PersistenceKit leaves open, so the next write
    /// starts clean; the commit's error is returned either way. A reconnect that fails is not reported here. If
    /// the new connection could not be made, the store keeps the old one with its transaction open: the next
    /// write fails, and reads through the writer see that transaction's rows.
    pub(super) fn write_transaction<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.require_writer()?;
        let rows = self.rows();
        let mut commit_failed = false;
        let result = in_transaction(
            rows.as_ref(),
            || work(rows.as_ref()),
            || commit_failed = true,
        );
        drop(rows);
        if commit_failed {
            let _ = self.reconnect();
        }
        result
    }
}
