//! Give a node's span in UTF-8 bytes of the walk source.

use super::WalkSource;
use ::tree_sitter::Node;
use std::ops::Range;

impl WalkSource<'_> {
    /// The node's span in UTF-8 bytes of the source, read through the layer.
    pub fn byte_range(&self, node: Node<'_>) -> Range<usize> {
        self.layer.byte_range(node)
    }
}
