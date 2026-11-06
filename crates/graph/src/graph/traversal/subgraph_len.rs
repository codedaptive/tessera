//! `Subgraph::len`: the number of nodes.

use super::subgraph::Subgraph;

impl Subgraph {
    /// Number of nodes.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
}
