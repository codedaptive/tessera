//! The `PositionLayer` type: the layer for the walker's node positions.

use super::OffsetMap;

/// The layer for the walker's node positions. The walker's context holds one (`ExtractorContext::layer`) and
/// hands it to hooks inside a `WalkSource`; the walker reads every node position through it. It answers in UTF-8
/// bytes of the source the walker slices, whichever encoding the tree was parsed in.
///
/// `ExtractorContext::position` takes a row and a UTF-8 byte; both come from this layer.
#[derive(Clone, Debug)]
pub struct PositionLayer {
    pub(super) map: OffsetMap,
}

impl PositionLayer {
    pub fn new(map: OffsetMap) -> Self {
        Self { map }
    }
}
