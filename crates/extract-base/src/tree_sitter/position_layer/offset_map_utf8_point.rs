//! Convert a tree-sitter point to a point whose column is in UTF-8 bytes.

use super::{OffsetMap, ParseEncoding};
use ::tree_sitter::Point;

impl OffsetMap {
    /// The tree-sitter point with its column in UTF-8 bytes from the row start. `Utf8` is the identity. `Utf16`
    /// keeps the row (both split rows on `\n`) and maps the column through the row's start unit; a row past the
    /// last is read against the last row.
    pub fn utf8_point(&self, tree_point: Point) -> Point {
        if self.encoding == ParseEncoding::Utf8 {
            return tree_point;
        }
        let row = tree_point.row.min(self.row_units.len() - 1);
        let byte = self.utf8_byte(2 * self.row_units[row] + tree_point.column);
        Point::new(tree_point.row, byte.saturating_sub(self.row_bytes[row]))
    }
}
