//! `CatalogReads for LayeredStore`: the node catalog over a stack.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::CatalogReads;
use crate::database::search::CatalogNode;

/// The pin check (`shadowed_reads`), then one page of `merged_catalog_after`. Row ids ascend over the whole stack:
/// the base's rows keep their ids and this layer's own rows are `(depth << 40) | rowid` (`layered_row_id`), so a
/// caller pages with the last `row_id` as it pages one `Store`.
impl CatalogReads for LayeredStore {
    fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, StoreError> {
        let shadow = self.shadowed_reads()?;
        self.merged_catalog_after(&shadow, after_row_id, limit)
    }
}
