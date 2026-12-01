//! `LayeredStore::layered_park_references`: mark references failed in the overlay by layered row id.

use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use super::overlay_reference_ids::overlay_reference_ids;
use super::overlay_references::overlay_references;
use crate::database::base::store_error::StoreError;
use crate::database::writes::park_reference_rows::park_reference_rows;

impl LayeredStore {
    /// What `Store::park_references` does on one index, done to the merged view, in one overlay transaction: each
    /// reference's layered `row_id` is mapped to an overlay row (`overlay_reference_ids`, which copies a base row's
    /// key group in first, so its identical siblings keep their own status), then the overlay rows are parked
    /// (`park_reference_rows`). A reference without a row id, or with one naming no row the merged view shows, is
    /// skipped. Returns the rows changed, counted as one index counts them. The base is never written.
    pub(in crate::database) fn layered_park_references(&self, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
        let shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| {
            let ids: Vec<i64> = references.iter().filter_map(|reference| reference.row_id).collect();
            let locals = overlay_reference_ids(self, rows, &shadow, &ids)?;
            park_reference_rows(rows, &overlay_references(references, &locals))
        })
    }
}
