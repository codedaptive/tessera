//! Give a node's start as a UTF-8 byte of the walk source.

use super::WalkSource;
use ::tree_sitter::Node;

impl WalkSource<'_> {
    /// The node's start as a UTF-8 byte of the source, read through the layer.
    pub fn start_byte(&self, node: Node<'_>) -> usize {
        self.layer.start_byte(node)
    }
}
