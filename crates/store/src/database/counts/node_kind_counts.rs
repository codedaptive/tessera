//! `Store::node_kind_counts`: nodes per kind.

use ::shared::NodeKind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::counts::value_counts::value_counts;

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
