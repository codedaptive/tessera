//! `OverlayBase`: what a `LayeredStore` can be stacked over.

use super::layer_depth::LayerDepth;
use super::layered_row_ids::LayeredRowIds;
use crate::database::layered::{IndexRead, SegmentVocabReads, SyncReads};

/// The base a `LayeredStore`'s overlay applies over: anything the whole read API (`IndexRead`), the segment
/// vocabulary read (`SegmentVocabReads`), the sync reads (`SyncReads`) and the row-id lookups in its layered id space
/// (`LayeredRowIds`) can read, and that can move across threads as the store it backs can. Sealed by its supertraits
/// `LayerDepth` and `LayeredRowIds`, which code outside the crate cannot name: only `Store` (a full index) and
/// `LayeredStore` implement it, so a stack of overlays composes to any depth over one index.
pub trait OverlayBase: IndexRead + SegmentVocabReads + SyncReads + Send + Sync + LayerDepth + LayeredRowIds {}
