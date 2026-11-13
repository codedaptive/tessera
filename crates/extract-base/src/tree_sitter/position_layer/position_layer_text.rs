//! Slice a node's text from the UTF-8 source.

use super::PositionLayer;
use ::tree_sitter::Node;

impl PositionLayer {
    /// The node's text, sliced from the UTF-8 source the tree was parsed from.
    pub fn text<'s>(&self, node: Node<'_>, source: &'s str) -> &'s str {
        &source[self.byte_range(node)]
    }
}
