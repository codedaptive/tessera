//! `bump_revision`: move the revision counter on, inside the caller's write transaction.

use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::search::bump_counter::bump_counter;
use crate::database::search::revision_key::REVISION_KEY;

/// `bump_counter` on `REVISION_KEY`: one more than the stored value, or the clock in microseconds on a store with
/// none yet; returns the new value.
///
/// Called by `Store::write_transaction` after the work succeeded and before `COMMIT`: a rolled-back or failed
/// commit takes the new value with it.
pub(in crate::database) fn bump_revision(rows: &dyn RowStore) -> Result<u64, StoreError> {
    bump_counter(rows, REVISION_KEY)
}
