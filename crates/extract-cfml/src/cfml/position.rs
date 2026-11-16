//! Tag-walk positions as the fork reads them from web-tree-sitter.

use super::CfmlExtractor;
use ::tree_sitter::Point;

impl CfmlExtractor<'_> {
    /// The one-based line and zero-based UTF-16 column of `point` at byte `byte` of the file.
    pub(super) fn position(&self, point: Point, byte: usize) -> (u32, u32) {
        let line = u32::try_from(point.row + 1).unwrap_or(u32::MAX);
        (line, ::kernel::textutil::col16(self.source, &self.line_starts, point.row, byte))
    }
}
