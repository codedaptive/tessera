//! The `PositionLayer` type: the layer the walker reads node positions through.

use super::OffsetMap;

/// The layer the walker reads node positions through. It answers in UTF-8 bytes of the source the walker
/// slices, whichever encoding the tree was parsed in (S-115).
///
/// `ExtractorContext::position` takes a row and a UTF-8 byte; read both from this layer.
#[derive(Clone, Debug)]
pub struct PositionLayer {
    pub(super) map: OffsetMap,
}

impl PositionLayer {
    pub fn new(map: OffsetMap) -> Self {
        Self { map }
    }
}
