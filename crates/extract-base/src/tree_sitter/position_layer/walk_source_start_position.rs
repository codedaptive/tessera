//! Give a node's start point in the walk source, its column in UTF-8 bytes.

use super::WalkSource;
use ::tree_sitter::{Node, Point};

impl WalkSource<'_> {
    /// The node's start point, its column in UTF-8 bytes from the row start, read through the layer.
    pub fn start_position(&self, node: Node<'_>) -> Point {
        self.layer.start_position(node)
    }
}
