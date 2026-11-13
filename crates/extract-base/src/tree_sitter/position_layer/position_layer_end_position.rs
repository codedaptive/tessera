//! Give a node's end point with its column in UTF-8 bytes.

use super::PositionLayer;
use ::tree_sitter::{Node, Point};

impl PositionLayer {
    /// The node's end point, its column in UTF-8 bytes from the row start.
    pub fn end_position(&self, node: Node<'_>) -> Point {
        self.map.utf8_point(node.end_position())
    }
}
