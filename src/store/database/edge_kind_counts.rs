//! `Store::edge_kind_counts`: edges per kind.

use super::store::Store;
use super::store_error::StoreError;
use super::value_counts::value_counts;
use crate::shared::EdgeKind;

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
