//! The main visitor over a node's named children in source order.

use crate::extract::tree_sitter::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn visit_named_children(&mut self, node: Node) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.visit_node(child);
        }
    }
}
