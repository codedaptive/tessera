//! `LayerDepth`: a private supertrait that, with `LayeredRowIds`, seals `OverlayBase`. Code outside the crate cannot
//! name it, so it cannot implement `OverlayBase`.

/// How deep a layer sits in its stack.
pub trait LayerDepth {
    /// 0 for a full index; one more than its base for an overlay. A `LayeredStore` tags the row ids of its own
    /// rows with its depth, so ids from different layers of one stack never collide.
    fn layer_depth(&self) -> u32;
}
