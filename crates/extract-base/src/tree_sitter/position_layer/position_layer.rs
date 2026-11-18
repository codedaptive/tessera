//! The `PositionLayer` type: the layer for the walker's node positions.

use super::OffsetMap;

/// The layer for the walker's node positions. The walker's context holds one (`ExtractorContext::layer`) and
/// hands it to hooks inside a `WalkSource`; most walker reads still take positions straight off the node, which
/// agrees while the walker parses UTF-8 (step (b) of S-115 moves them onto the layer). It answers in UTF-8
/// bytes of the source the walker slices, whichever encoding the tree was parsed in.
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
