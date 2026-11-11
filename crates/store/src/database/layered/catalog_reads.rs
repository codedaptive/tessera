//! `CatalogReads`: the node catalog a search sidecar pages through.

use crate::database::base::store_error::StoreError;
use crate::database::search::CatalogNode;

/// The catalog search's sidecar reads today (crates/search/src/search/rank/node_catalog_refresh.rs). On a single
/// layer it answers as the `Store` method of the same name.
pub trait CatalogReads {
    fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, StoreError>;
}
