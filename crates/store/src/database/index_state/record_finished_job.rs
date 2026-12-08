//! `record_finished_job`: raise the write count and clear the incomplete and copied-in marks, inside the caller's
//! write transaction.

use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::search::read_counter::read_counter;
use crate::database::writes::delete_metadata::delete_metadata;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::{COPIED_IN_KEY, INDEX_INCOMPLETE_KEY, WRITE_COUNT_KEY};

/// Set the write count (`WRITE_COUNT_KEY`) to one more than it is, counting from 0 when it has never been written,
/// stamped `updated_at`, and delete the incomplete mark (`INDEX_INCOMPLETE_KEY`) and the copied-in mark
/// (`COPIED_IN_KEY`: a finished job ends a copy-in's catch-up, server spec rule 55); returns the new count. A plain
/// count of finished jobs (rule 52), not `bump_counter`'s clock start. An unreadable count fails and is
/// left as it is (`read_counter`). It checks no writer and opens no transaction; callers do.
pub(in crate::database) fn record_finished_job(
    rows: &dyn RowStore,
    updated_at: i64,
) -> Result<u64, StoreError> {
    let count = read_counter(rows, WRITE_COUNT_KEY)?
        .unwrap_or(0)
        .saturating_add(1);
    upsert_metadata(rows, WRITE_COUNT_KEY, &count.to_string(), updated_at)?;
    delete_metadata(rows, INDEX_INCOMPLETE_KEY)?;
    delete_metadata(rows, COPIED_IN_KEY)?;
    Ok(count)
}
