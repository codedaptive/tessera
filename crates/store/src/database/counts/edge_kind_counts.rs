//! `Store::edge_kind_counts`: edges per kind.

use crate::shared::EdgeKind;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::counts::value_counts::value_counts;

impl Store {
    /// The number of edges of each kind that has any, in `EdgeKind::ALL` order (the fork's `getStats` `edgesByKind`).
    pub fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        value_counts(
            self.rows().as_ref(),
            "edges",
            "kind",
            EdgeKind::ALL,
            EdgeKind::as_str,
        )
    }
}
