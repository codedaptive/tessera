//! The `PositionLayer` type: the layer for the walker's node positions; no caller yet.

use super::OffsetMap;

/// The layer for the walker's node positions; no caller reads it yet (step (b) of S-115 moves the walker onto
/// it). It answers in UTF-8 bytes of the source the walker slices, whichever encoding the tree was parsed in.
///
/// `ExtractorContext::position` takes a row and a UTF-8 byte; both are to come from this layer.
#[derive(Clone, Debug)]
pub struct PositionLayer {
    pub(super) map: OffsetMap,
}

impl PositionLayer {
    pub fn new(map: OffsetMap) -> Self {
        Self { map }
    }
}
