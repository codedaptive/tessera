//! `OverlayBase for LayeredStore`: an overlay can itself be the base of another.

use super::layered_store::LayeredStore;
use super::overlay_base::sealed::LayerDepth;
use super::overlay_base::OverlayBase;

/// An overlay sits one deeper than its base. As a base it answers its merged view through `IndexRead`, so the
/// layer above filters that view with its own shadow.
impl LayerDepth for LayeredStore {
    fn layer_depth(&self) -> u32 {
        self.depth
    }
}

impl OverlayBase for LayeredStore {}
