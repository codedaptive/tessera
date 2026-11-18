//! Give a node's end as a UTF-8 byte of the walk source.

use super::WalkSource;
use ::tree_sitter::Node;

impl WalkSource<'_> {
    /// The node's end as a UTF-8 byte of the source, read through the layer.
    pub fn end_byte(&self, node: Node<'_>) -> usize {
        self.layer.end_byte(node)
    }
}
