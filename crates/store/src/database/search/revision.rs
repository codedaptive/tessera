//! `Store::revision`: the counter of committed write transactions; the stamp a search sidecar checks against.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search::read_revision::read_revision;
use crate::database::layered::IndexLayer;

impl Store {
    /// A counter that moves on with every committed `Store::write_transaction`, whether or not it changed a row:
    /// each `write_batch`, `replace_file_rows`, `delete_file_rows`, `delete_edges_by_id`,
    /// `replace_edges_with_references`, `park_references`, `requeue_parked_references`,
    /// `requeue_parked_references_by_language`, `requeue_retryable_parked_references`, `delete_references_by_row_id`,
    /// `persist_resolve_batch`, `replace_synthesized_edges`, `fill_search_counts`, `finish_index_job` and
    /// `finish_index_job_removing` that commits.
    /// A rolled-back or failed commit does not move it; `set_metadata` and `begin_index_job` do not either (they are
    /// not write transactions). 0 on a store no write has committed to. A reader sees each commit's value from its
    /// next call.
    ///
    /// Equal values mean no write committed in between; the value itself means nothing else (the first commit
    /// starts it from the clock, see `bump_counter`). One primary-key read. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the overlay's own counter while its pin is current (`IndexLayer for
    /// LayeredStore`).
    pub fn revision(&self) -> Result<u64, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return IndexLayer::revision(layer);
        }
        Ok(read_revision(self.rows().as_ref())?.unwrap_or(0))
    }
}
