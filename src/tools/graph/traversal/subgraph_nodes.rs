//! `Subgraph::nodes`: the nodes in collection order.

use crate::shared::Node;

use super::subgraph::Subgraph;

impl Subgraph {
    /// The nodes, in the order first collected.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
}
