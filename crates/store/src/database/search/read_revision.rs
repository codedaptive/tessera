//! `read_revision`: the revision counter as stored.

use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::search::read_counter::read_counter;
use crate::database::search::revision_key::REVISION_KEY;

/// The counter under `REVISION_KEY` on `rows`, or `None` when no write transaction has committed yet: `read_counter`
/// on that key, so an unreadable value is `RowError::UnknownValue`.
pub(in crate::database) fn read_revision(
    rows: &dyn RowStore,
) -> Result<Option<u64>, StoreError> {
    read_counter(rows, REVISION_KEY)
}
