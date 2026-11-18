//! Find the smallest node spanning a range given in UTF-8 bytes of the walk source.

use super::WalkSource;
use ::tree_sitter::Node;
use std::ops::Range;

impl WalkSource<'_> {
    /// The smallest node under `root` that spans `range`, given in UTF-8 bytes of the source, found through
    /// the layer.
    pub fn descendant_for_byte_range<'tree>(&self, root: Node<'tree>, range: Range<usize>) -> Option<Node<'tree>> {
        self.layer.descendant_for_byte_range(root, range)
    }
}
