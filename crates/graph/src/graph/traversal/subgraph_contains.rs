//! `Subgraph::contains`: whether a node was collected.

use super::subgraph::Subgraph;

impl Subgraph {
    /// Whether a node with this id was collected.
    pub fn contains(&self, id: &str) -> bool {
        self.index.contains_key(id)
    }
}
