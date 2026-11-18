//! Find the smallest node spanning a range given in UTF-8 bytes of the source.

use super::PositionLayer;
use ::tree_sitter::Node;
use std::ops::Range;

impl PositionLayer {
    /// The smallest node under `root` that spans `range`, given in UTF-8 bytes of the source; both ends are
    /// mapped to the tree's offsets before tree-sitter is asked.
    pub fn descendant_for_byte_range<'tree>(&self, root: Node<'tree>, range: Range<usize>) -> Option<Node<'tree>> {
        root.descendant_for_byte_range(self.map.tree_byte(range.start), self.map.tree_byte(range.end))
    }
}
