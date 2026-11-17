//! `Store::write_transaction`: one write transaction on the writer's connection, recovered after a failed commit.

use persistence_kit::RowStore;

use crate::database::base::change_counting_rows::ChangeCountingRows;
use crate::database::base::in_transaction::in_transaction;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search::bump_counter::bump_counter;
use crate::database::search::bump_revision::bump_revision;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;

impl Store {
    /// Refuse a reader (`StoreError::ReadOnly`), then run `work` on the connection's rows in one transaction
    /// (`in_transaction`): all of it or, on an error, none of it. `work` writes through `ChangeCountingRows`, which
    /// notes whether it changed index content. When `work` succeeds, in the same transaction, the revision counter
    /// moves on (`bump_revision`), so `Store::revision` changes exactly when a write transaction commits; and, only
    /// when the work changed index content, the content revision moves on too (`bump_counter` on
    /// `CONTENT_REVISION_KEY`, read by `Store::content_revision`). An error from `work` or either bump rolls all of
    /// it back, and a failed `COMMIT` leaves both counters where they were. After a failed `COMMIT` the connection
    /// is replaced (`Store::reconnect`), which closes a transaction PersistenceKit v1.1.0 leaves open, so the next write
    /// starts clean; the commit's error is returned either way. A reconnect that fails is not reported here. If the
    /// new connection could not be made, the store keeps the old one, and where the Kit left its transaction
    /// open (v1.1.0) the next write fails and reads through the writer see that transaction's rows.
    pub(in crate::database) fn write_transaction<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.require_writer()?;
        let storage = self.storage();
        let rows = self.rows();
        let mut commit_failed = false;
        let result = in_transaction(
            storage.as_ref(),
            || {
                let counting = ChangeCountingRows::new(rows.as_ref());
                let value = work(&counting)?;
                bump_revision(rows.as_ref())?;
                if counting.changed() {
                    bump_counter(rows.as_ref(), CONTENT_REVISION_KEY)?;
                }
                Ok(value)
            },
            || commit_failed = true,
        );
        drop(rows);
        drop(storage);
        if commit_failed {
            let _ = self.reconnect();
        }
        result
    }
}
