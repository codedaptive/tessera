//! `Subgraph::get`: the node with an id.

use crate::shared::Node;

use super::subgraph::Subgraph;

impl Subgraph {
    /// The node with this id.
    pub fn get(&self, id: &str) -> Option<&Node> {
        self.index.get(id).map(|&at| &self.nodes[at])
    }
}
