//! `OverlayBase`: what a `LayeredStore` can be stacked over.

use crate::database::layered::IndexRead;

/// The base a `LayeredStore`'s overlay applies over: anything the whole read API can read, and that can move across
/// threads as the store it backs can. Sealed: only `Store` (a full index) and `LayeredStore` implement it, so a stack
/// of overlays composes to any depth over one index.
pub trait OverlayBase: IndexRead + Send + Sync + sealed::LayerDepth {}

/// The private supertrait that seals `OverlayBase`: code outside the crate cannot name it, so it can neither
/// implement `OverlayBase` nor call `layer_depth`.
pub(in crate::database) mod sealed {
    /// How deep a layer sits in its stack.
    pub trait LayerDepth {
        /// 0 for a full index; one more than its base for an overlay. A `LayeredStore` tags the row ids of its own
        /// rows with its depth, so ids from different layers of one stack never collide.
        fn layer_depth(&self) -> u32;
    }
}
