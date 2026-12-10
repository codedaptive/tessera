//! `OverlayBase for LayeredStore`: an overlay can itself be the base of another.

use ::shared::UnresolvedReference;

use super::failed_references_base::FailedReferencesBase;
use super::layer_depth::LayerDepth;
use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::base::store_error::StoreError;

/// An overlay sits one deeper than its base. As a base it answers its merged view through `IndexRead`, so the
/// layer above filters that view with its own shadow, its vocabulary union through `SegmentVocabReads`, its
/// sync reads' merged view through `SyncReads`, its merged top-level signature nodes through
/// `TopLevelSignatureNodes`, and its merged failed references by tail or full name, unpaired, through
/// `FailedReferencesBase`, which the layer above pairs on its own merged view.
impl LayerDepth for LayeredStore {
    fn layer_depth(&self) -> u32 {
        self.depth
    }
}

impl FailedReferencesBase for LayeredStore {
    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_by_tail_unpaired(tails)
    }

    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_by_full_name_unpaired(names)
    }
}

impl OverlayBase for LayeredStore {}
