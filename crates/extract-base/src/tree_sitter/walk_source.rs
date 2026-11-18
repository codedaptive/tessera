//! The context's source paired with its position layer.

use super::{ExtractorContext, WalkSource};

impl<'a> ExtractorContext<'a> {
    /// The walked source and the layer for the walker tree's positions, copied out so the result never borrows
    /// the context.
    pub fn walk_source(&self) -> WalkSource<'a> {
        WalkSource { text: self.source, layer: self.layer }
    }
}
