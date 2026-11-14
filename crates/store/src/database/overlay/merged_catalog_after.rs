//! `LayeredStore::merged_catalog_after`: one page of the stack's node catalog.

use super::layered_page::layered_page;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::search::CatalogNode;

impl LayeredStore {
    /// At most `limit` catalog rows above the layered row id `after`: the base's rows `shadow` does not hide (their
    /// ids unchanged), then the overlay's (ids tagged with this layer's depth), as `layered_page` pages them. No pin
    /// check: the caller made `shadow` with `shadowed_reads`, which ran it.
    pub(in crate::database) fn merged_catalog_after(
        &self,
        shadow: &ShadowedReads,
        after: i64,
        limit: usize,
    ) -> Result<Vec<CatalogNode>, StoreError> {
        layered_page(
            self.depth,
            after,
            limit,
            |after, limit| self.base.node_catalog_after(after, limit),
            |after, limit| self.overlay.node_catalog_after(after, limit),
            |row: &CatalogNode| shadow.hides_node(&row.id),
        )
    }
}
