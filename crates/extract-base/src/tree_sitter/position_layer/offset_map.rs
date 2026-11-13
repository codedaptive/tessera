//! The `OffsetMap` type: tables mapping tree-sitter positions of a UTF-16 parse back to UTF-8 bytes of the source.

use super::ParseEncoding;

/// Maps tree-sitter positions back to UTF-8 bytes of the parsed source.
///
/// The walker slices the UTF-8 source, but a UTF-16 parse (S-115) reports bytes of the UTF-16 input, two per
/// code unit. For `Utf8` the map holds nothing and answers with the identity.
#[derive(Clone, Debug)]
pub struct OffsetMap {
    pub(super) encoding: ParseEncoding,
    /// Per UTF-16 code unit, the UTF-8 byte where that unit's character begins (a low surrogate gives its
    /// character's start); one entry more than there are units, the last being the source length.
    pub(super) unit_bytes: Vec<usize>,
    /// The UTF-16 unit index of each row start; rows split on `\n` only, as tree-sitter counts them.
    pub(super) row_units: Vec<usize>,
    /// The UTF-8 byte of each row start, one per entry of `row_units`.
    pub(super) row_bytes: Vec<usize>,
}

impl OffsetMap {
    pub fn new(source: &str, encoding: ParseEncoding) -> Self {
        let mut map = Self { encoding, unit_bytes: Vec::new(), row_units: Vec::new(), row_bytes: Vec::new() };
        if encoding == ParseEncoding::Utf8 {
            return map;
        }
        map.row_units.push(0);
        for (byte, ch) in source.char_indices() {
            map.unit_bytes.extend(std::iter::repeat_n(byte, ch.len_utf16()));
            if ch == '\n' {
                map.row_units.push(map.unit_bytes.len());
            }
        }
        map.unit_bytes.push(source.len());
        map.row_bytes = ::kernel::textutil::line_starts(source);
        map
    }
}
