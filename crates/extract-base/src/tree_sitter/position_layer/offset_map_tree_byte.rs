//! Convert a UTF-8 byte of the source to a tree-sitter byte offset.

use super::{OffsetMap, ParseEncoding};

impl OffsetMap {
    /// The tree-sitter byte offset of a UTF-8 byte of the source, the inverse of `utf8_byte`. `Utf8` is the
    /// identity, unclamped. `Utf16` answers two bytes per code unit, at the first unit whose character starts at
    /// or after the byte (a byte inside a character rounds up to the next one); a byte at or past the end answers
    /// with two bytes per unit of the whole source.
    pub fn tree_byte(&self, utf8_byte: usize) -> usize {
        match self.encoding {
            ParseEncoding::Utf8 => utf8_byte,
            ParseEncoding::Utf16 => {
                2 * self.unit_bytes.partition_point(|&byte| byte < utf8_byte).min(self.unit_bytes.len() - 1)
            }
        }
    }
}
