//! A walk source over the identity layer, for a tree parsed in UTF-8.

use super::{PositionLayer, WalkSource};

impl<'a> WalkSource<'a> {
    /// `text` over the identity layer. For a tree parsed in UTF-8 outside the walker, and for tests; never for a
    /// node of the walker's tree, whose positions only the walker's own layer reads correctly.
    pub fn utf8(text: &'a str) -> Self {
        Self { text, layer: PositionLayer::identity() }
    }
}
