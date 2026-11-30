//! `OverlayBase`: what a `LayeredStore` can be stacked over.

use super::layer_depth::LayerDepth;
use crate::database::layered::{IndexRead, SegmentVocabReads, SyncReads};

/// The base a `LayeredStore`'s overlay applies over: anything the whole read API (`IndexRead`), the segment
/// vocabulary read (`SegmentVocabReads`) and the sync reads (`SyncReads`) can read, and that can move across threads
/// as the store it backs can. Sealed by its supertrait `LayerDepth`, which code outside the crate cannot name: only
/// `Store` (a full index) and `LayeredStore` implement it, so a stack of overlays composes to any depth over one index.
pub trait OverlayBase: IndexRead + SegmentVocabReads + SyncReads + Send + Sync + LayerDepth {}
