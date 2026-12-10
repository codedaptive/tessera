//! `OverlayBase`: what a `LayeredStore` can be stacked over.

use super::failed_parse_count_at::FailedParseCountAt;
use super::failed_references_base::FailedReferencesBase;
use super::layer_depth::LayerDepth;
use super::layer_stamps::LayerStamps;
use super::layered_row_ids::LayeredRowIds;
use super::top_level_signature_nodes::TopLevelSignatureNodes;
use crate::database::layered::{IndexRead, SegmentVocabReads, SyncReads, TopLevelSignatureReads};

/// The base a `LayeredStore`'s overlay applies over: anything the whole read API (`IndexRead`), the segment
/// vocabulary read (`SegmentVocabReads`), the sync reads (`SyncReads`), the top-level signature read
/// (`TopLevelSignatureReads`, its full nodes through `TopLevelSignatureNodes`) and the row-id lookups in its layered
/// id space (`LayeredRowIds`) can read, and that can move across threads as the store it backs can; its stamps
/// (`LayerStamps`) are what `LayeredStore::read_one_state` reads its layers' states from, and its failed-parse,
/// no-extractor and fallback-only counts and maps at given paths (`FailedParseCountAt`) are what a layer above takes
/// away for the paths it shadows; its failed references by tail or full name (`FailedReferencesBase`) it answers
/// unpaired, and the layer above pairs them on its merged view. Sealed by its supertraits `LayerDepth`,
/// `LayeredRowIds`, `LayerStamps`, `TopLevelSignatureNodes`, `FailedParseCountAt` and `FailedReferencesBase`, which
/// code outside the crate cannot name: only `Store` (a full index) and `LayeredStore` implement it, so a stack of
/// overlays composes to any depth over one index.
pub trait OverlayBase:
    IndexRead
    + SegmentVocabReads
    + SyncReads
    + TopLevelSignatureReads
    + Send
    + Sync
    + LayerDepth
    + LayeredRowIds
    + LayerStamps
    + TopLevelSignatureNodes
    + FailedParseCountAt
    + FailedReferencesBase
{
}
