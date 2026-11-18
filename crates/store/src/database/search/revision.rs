//! `Store::revision`: the change stamp a search sidecar checks against.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search::read_revision::read_revision;

impl Store {
    /// A counter that moves on with every committed `Store::write_transaction`, whether or not it changed a row:
    /// each `write_batch`, `replace_file_rows`, `delete_file_rows`, `delete_edges_by_id`,
    /// `replace_edges_with_references`, `park_references`, `requeue_parked_references`,
    /// `requeue_parked_references_by_language`, `requeue_retryable_parked_references`, `delete_references_by_row_id`,
    /// `persist_resolve_batch` and `replace_synthesized_edges` that commits, and the writer open's one-time search-count backfill after the
    /// version 3 migration. A rolled-back or failed commit does not move it; `set_metadata` does not either (it is
    /// not a write transaction). 0 on a store no write has committed to. A reader sees each commit's value from its
    /// next call.
    ///
    /// Equal values mean no write committed in between; the value itself means nothing else (the first commit
    /// starts it from the clock, see `bump_counter`). One primary-key read.
    pub fn revision(&self) -> Result<u64, StoreError> {
        Ok(read_revision(self.rows().as_ref())?.unwrap_or(0))
    }
}
