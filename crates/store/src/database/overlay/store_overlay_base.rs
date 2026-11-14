//! `OverlayBase for Store`: a full index is the bottom of a stack.

use super::overlay_base::sealed::LayerDepth;
use super::overlay_base::OverlayBase;
use crate::database::base::store::Store;

/// A full index sits at depth 0: its row ids are its own SQLite row ids, unchanged.
impl LayerDepth for Store {
    fn layer_depth(&self) -> u32 {
        0
    }
}

impl OverlayBase for Store {}
