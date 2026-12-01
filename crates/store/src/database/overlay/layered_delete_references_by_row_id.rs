//! `LayeredStore::layered_delete_references_by_row_id`: delete references from the overlay by layered row id.

use super::layered_store::LayeredStore;
use super::overlay_reference_ids::overlay_reference_ids;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_reference_rows::delete_reference_rows;

impl LayeredStore {
    /// What `Store::delete_references_by_row_id` does on one index, done to the merged view, in one overlay
    /// transaction: each layered id is mapped to an overlay row (`overlay_reference_ids`, which copies a base row's
    /// key group in first, so its identical siblings stay), then those rows are deleted (`delete_reference_rows`).
    /// Returns the rows removed: an id naming no row the merged view shows removes nothing, and a repeated id counts
    /// once. The base is never written.
    pub(in crate::database) fn layered_delete_references_by_row_id(&self, row_ids: &[i64]) -> Result<usize, StoreError> {
        let shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| {
            let locals = overlay_reference_ids(self, rows, &shadow, row_ids)?;
            let ids: Vec<i64> = row_ids.iter().filter_map(|id| locals.get(id).copied()).collect();
            delete_reference_rows(rows, &ids)
        })
    }
}
