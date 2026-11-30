//! `Store::edge_kind_counts`: edges per kind.

use ::shared::EdgeKind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::CountReads;
use crate::database::counts::value_counts::value_counts;

impl Store {
    /// The number of edges of each kind that has any, in `EdgeKind::ALL` order (the fork's `getStats` `edgesByKind`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`CountReads
    /// for LayeredStore`).
    pub fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return CountReads::edge_kind_counts(layer);
        }
        value_counts(
            self.rows().as_ref(),
            "edges",
            "kind",
            EdgeKind::ALL,
            EdgeKind::as_str,
        )
    }
}
