//! Give a node's span in UTF-8 bytes of the source.

use super::PositionLayer;
use ::tree_sitter::Node;
use std::ops::Range;

impl PositionLayer {
    /// The node's span in UTF-8 bytes of the source.
    pub fn byte_range(&self, node: Node<'_>) -> Range<usize> {
        self.start_byte(node)..self.end_byte(node)
    }
}
