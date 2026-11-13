//! Give a node's start point with its column in UTF-8 bytes.

use super::PositionLayer;
use ::tree_sitter::{Node, Point};

impl PositionLayer {
    /// The node's start point, its column in UTF-8 bytes from the row start.
    pub fn start_position(&self, node: Node<'_>) -> Point {
        self.map.utf8_point(node.start_position())
    }
}
