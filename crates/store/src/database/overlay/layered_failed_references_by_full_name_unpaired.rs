//! `LayeredStore::layered_failed_references_by_full_name_unpaired`: the failed references with some full names over a
//! stack, before pairing.
//! No sibling test: proved through the layered read ZITs (`overlay/layered_failed_references_with_full_name_tests.rs`)
//! and the depth-two ZIT `zit_failed_references_pair_base_reference_with_top_overlay_only_node`
//! (`overlay/layered_store_overlay_base_tests.rs`); its behaviour needs the zone's real stores.

use ::shared::UnresolvedReference;

use super::encode::encode;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// The base's failed references with a full name in `names` that the overlay does not hide (row ids unchanged),
    /// and the overlay's, by full name and whether or not their from-node is in the overlay (a base reference parked
    /// through the layer is written into the overlay), with layered row ids as `references_from` maps them. Nothing
    /// is paired with a node; unordered.
    pub(super) fn layered_failed_references_by_full_name_unpaired(
        &self,
        names: &[&str],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut references: Vec<UnresolvedReference> = self
            .base
            .failed_references_by_full_name_unpaired(names)?
            .into_iter()
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.overlay.failed_references_by_full_name(names)?.into_iter().map(|mut reference| {
            reference.row_id = reference
                .row_id
                .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.depth, id)));
            reference
        }));
        Ok(references)
    }
}
