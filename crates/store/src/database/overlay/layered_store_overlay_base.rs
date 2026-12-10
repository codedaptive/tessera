//! `OverlayBase for LayeredStore`: an overlay can itself be the base of another.

use ::shared::{Node, UnresolvedReference};

use super::failed_references_with_full_name_base::FailedReferencesWithFullNameBase;
use super::layer_depth::LayerDepth;
use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::base::store_error::StoreError;

/// An overlay sits one deeper than its base. As a base it answers its merged view through `IndexRead`, so the
/// layer above filters that view with its own shadow, its vocabulary union through `SegmentVocabReads`, its
/// sync reads' merged view through `SyncReads`, its merged top-level signature nodes through
/// `TopLevelSignatureNodes`, and its merged failed references with some full names through
/// `FailedReferencesWithFullNameBase`.
impl LayerDepth for LayeredStore {
    fn layer_depth(&self) -> u32 {
        self.depth
    }
}

impl FailedReferencesWithFullNameBase for LayeredStore {
    fn failed_references_with_full_name(&self, names: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        self.layered_failed_references_with_full_name(names)
    }
}

impl OverlayBase for LayeredStore {}
