//! Give a node's end as a UTF-8 byte of the source.

use super::PositionLayer;
use ::tree_sitter::Node;

impl PositionLayer {
    /// The node's end as a UTF-8 byte of the source.
    pub fn end_byte(&self, node: Node<'_>) -> usize {
        self.map.utf8_byte(node.end_byte())
    }
}
