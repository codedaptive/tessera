//! Give a node's start as a UTF-8 byte of the source.

use super::PositionLayer;
use ::tree_sitter::Node;

impl PositionLayer {
    /// The node's start as a UTF-8 byte of the source.
    pub fn start_byte(&self, node: Node<'_>) -> usize {
        self.map.utf8_byte(node.start_byte())
    }
}
