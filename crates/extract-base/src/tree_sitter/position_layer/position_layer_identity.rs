//! The identity position layer, for a tree parsed in UTF-8.

use super::{OffsetMap, ParseEncoding, PositionLayer};

/// A `Utf8` layer with empty tables: every position answers as tree-sitter reports it.
static IDENTITY: PositionLayer = PositionLayer {
    map: OffsetMap {
        encoding: ParseEncoding::Utf8,
        unit_bytes: Vec::new(),
        row_units: Vec::new(),
        row_bytes: Vec::new(),
    },
};

impl PositionLayer {
    /// The shared identity layer, for a tree parsed in UTF-8: its positions are already UTF-8 bytes.
    pub fn identity() -> &'static PositionLayer {
        &IDENTITY
    }
}
