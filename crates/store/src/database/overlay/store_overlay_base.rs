//! `OverlayBase for Store`: a full index is the bottom of a stack.

use ::shared::{Node, UnresolvedReference};

use super::failed_references_with_full_name_base::FailedReferencesWithFullNameBase;
use super::layer_depth::LayerDepth;
use super::overlay_base::OverlayBase;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// A full index sits at depth 0: its row ids are its own SQLite row ids, unchanged.
impl LayerDepth for Store {
    fn layer_depth(&self) -> u32 {
        0
    }
}

/// A full index answers its own failed references with some full names (the inherent read).
impl FailedReferencesWithFullNameBase for Store {
    fn failed_references_with_full_name(&self, names: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        Store::failed_references_with_full_name(self, names)
    }
}

impl OverlayBase for Store {}
