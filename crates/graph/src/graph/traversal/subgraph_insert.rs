//! `Subgraph::insert`: adds a node.

use crate::shared::Node;

use super::subgraph::Subgraph;

impl Subgraph {
    /// Add `node`, or replace the node with its id where it already stands (a JavaScript `Map.set`).
    pub fn insert(&mut self, node: Node) {
        match self.index.get(&node.id) {
            Some(&at) => self.nodes[at] = node,
            None => {
                self.index.insert(node.id.clone(), self.nodes.len());
                self.nodes.push(node);
            }
        }
    }
}
