//! Slice a node's text from the walk source.

use super::WalkSource;
use ::tree_sitter::Node;

impl<'a> WalkSource<'a> {
    /// The node's text, sliced from the source through the layer; it borrows the text, not this value.
    pub fn node_text(&self, node: Node<'_>) -> &'a str {
        self.layer.text(node, self.text)
    }
}
