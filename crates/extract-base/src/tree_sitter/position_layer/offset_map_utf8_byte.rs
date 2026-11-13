//! Convert a tree-sitter byte offset to a UTF-8 byte of the source.

use super::{OffsetMap, ParseEncoding};

impl OffsetMap {
    /// The UTF-8 byte of the source at a tree-sitter byte offset. `Utf8` is the identity, unclamped. `Utf16`
    /// reads the code unit (two tree bytes per unit) and answers with its character's start; an offset past the
    /// end answers with the source length, the map's last entry.
    pub fn utf8_byte(&self, tree_byte: usize) -> usize {
        match self.encoding {
            ParseEncoding::Utf8 => tree_byte,
            ParseEncoding::Utf16 => self.unit_bytes[(tree_byte / 2).min(self.unit_bytes.len() - 1)],
        }
    }
}
