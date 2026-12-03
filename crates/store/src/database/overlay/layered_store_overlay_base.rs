//! `OverlayBase for LayeredStore`: an overlay can itself be the base of another.

use super::layer_depth::LayerDepth;
use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;

/// An overlay sits one deeper than its base. As a base it answers its merged view through `IndexRead`, so the
/// layer above filters that view with its own shadow, its vocabulary union through `SegmentVocabReads`, its
/// sync reads' merged view through `SyncReads`, and its merged top-level signature nodes through
/// `TopLevelSignatureNodes`.
impl LayerDepth for LayeredStore {
    fn layer_depth(&self) -> u32 {
        self.depth
    }
}

impl OverlayBase for LayeredStore {}
