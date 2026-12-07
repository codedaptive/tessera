//! `LayeredStore::merged_segmentable_name_pages`: the merged view's segmentable names, one catalog page at a time.

use std::collections::BTreeSet;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::CatalogReads;
use crate::database::segment_vocab::is_segmentable_kind::is_segmentable_kind;

/// Merged catalog rows per page: the plain heal's page size (`REBUILD_PAGE` in
/// `segment_vocab/heal_segment_vocab_if_empty_before.rs`), which keeps each hold on SQLite's write lock short for
/// readers when the visitor writes.
const PAGE: usize = 2000;

impl LayeredStore {
    /// Page the merged catalog (`CatalogReads::node_catalog_after`) `PAGE` rows at a time and hand `visit` the
    /// distinct names of each page's nodes of a segmentable kind (`is_segmentable_kind`). A name on several pages is
    /// handed once per page. Stops at the first error, from a read or from `visit`.
    pub(super) fn merged_segmentable_name_pages(
        &self,
        mut visit: impl FnMut(BTreeSet<&str>) -> Result<(), StoreError>,
    ) -> Result<(), StoreError> {
        let mut after = 0;
        loop {
            let page = CatalogReads::node_catalog_after(self, after, PAGE)?;
            let Some(last) = page.last() else { return Ok(()) };
            after = last.row_id;
            visit(page.iter().filter(|node| is_segmentable_kind(node.kind)).map(|node| node.name.as_str()).collect())?;
        }
    }
}
