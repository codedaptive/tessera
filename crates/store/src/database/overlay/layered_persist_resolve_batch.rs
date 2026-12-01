//! `LayeredStore::layered_persist_resolve_batch`: a resolve batch written into the overlay by layered row id.

use ::shared::{Edge, UnresolvedReference};

use super::layered_store::LayeredStore;
use super::overlay_reference_ids::overlay_reference_ids;
use super::overlay_references::overlay_references;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_reference_rows::delete_reference_rows;
use crate::database::writes::park_reference_rows::park_reference_rows;
use crate::database::writes::resolve_batch_report::ResolveBatchReport;
use crate::database::writes::store_batch::StoreBatch;

impl LayeredStore {
    /// What `Store::persist_resolve_batch` does on one index, done to the merged view, in one overlay transaction:
    /// the layered ids of `resolved_row_ids` and `failed` are mapped to overlay rows (`overlay_reference_ids`, which
    /// copies a base row's key group in first), then `edges` are written (`write_merged_rows`: an edge a visible base
    /// edge already has counts as a duplicate, as one index keeps the edge it holds), the resolved rows deleted and
    /// the failed ones parked by their overlay row ids. An id naming no row the merged view shows is skipped, as one
    /// index skips an unknown id, so the report's counts are one index's. The base is never written; a failure in
    /// any step leaves the overlay as it was.
    pub(in crate::database) fn layered_persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport, StoreError> {
        let shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| {
            let ids: Vec<i64> =
                resolved_row_ids.iter().copied().chain(failed.iter().filter_map(|reference| reference.row_id)).collect();
            let locals = overlay_reference_ids(self, rows, &shadow, &ids)?;
            let written = write_merged_rows(rows, &*self.base, &shadow, &StoreBatch { edges, ..StoreBatch::default() })?;
            let resolved: Vec<i64> = resolved_row_ids.iter().filter_map(|id| locals.get(id).copied()).collect();
            let deleted = delete_reference_rows(rows, &resolved)?;
            let parked = park_reference_rows(rows, &overlay_references(failed, &locals))?;
            Ok(ResolveBatchReport { written, deleted, parked })
        })
    }
}
