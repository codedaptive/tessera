//! `MemoryContext::add_node`.

use super::MemoryContext;
use crate::shared::Node;

impl MemoryContext {
    /// Adds a node. Lookups return nodes in the order they were added. A second node with the same id replaces the
    /// id's entry for `get_node_by_id` but both stay in the name and file lookups.
    pub fn add_node(&mut self, node: Node) {
        let index = self.nodes.len();
        self.by_id.insert(node.id.clone(), index);
        self.by_name
            .entry(node.name.clone())
            .or_default()
            .push(index);
        self.by_qualified_name
            .entry(node.qualified_name.clone())
            .or_default()
            .push(index);
        self.by_file
            .entry(node.file_path.clone())
            .or_default()
            .push(index);
        self.nodes.push(node);
    }
}
