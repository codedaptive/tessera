//! `Subgraph::is_empty`: whether no node was collected.

use super::subgraph::Subgraph;

impl Subgraph {
    /// Whether no node was collected.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
