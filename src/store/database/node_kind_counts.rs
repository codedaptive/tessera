//! `Store::node_kind_counts`: nodes per kind.

use super::store::Store;
use super::store_error::StoreError;
use super::value_counts::value_counts;
use crate::shared::NodeKind;

impl Store {
    /// The number of nodes of each kind that has any, in `NodeKind::ALL` order (the fork's `getStats` `nodesByKind`).
    pub fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        value_counts(
            self.rows().as_ref(),
            "nodes",
            "kind",
            NodeKind::ALL,
            NodeKind::as_str,
        )
    }
}
