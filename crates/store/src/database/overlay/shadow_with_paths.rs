//! `shadow_with_paths`: an overlay's shadow once it also hides more paths.

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

/// `shadow` with `paths` shadowed as well, and the base's nodes at the paths it did not shadow yet hidden (a replaced
/// node at one of them is hidden by its path from then on): what the
/// overlay hides once a write in progress has tombstoned those paths or written their `files` rows. A write decides
/// which base rows its later steps see by it, inside one overlay transaction, before the overlay's tables say so.
pub(in crate::database) fn shadow_with_paths(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    paths: &[&str],
) -> Result<ShadowedReads, StoreError> {
    let mut shadowed = shadow.paths().clone();
    let mut nodes = shadow.nodes().to_vec();
    for path in paths {
        if shadowed.insert((*path).to_string()) {
            nodes.extend(base.nodes_by_file(path)?);
        }
    }
    let wider = ShadowedReads::new(shadowed, nodes, shadow.edge_overrides().clone(), shadow.reference_overrides().clone());
    Ok(wider.with_replaced(shadow.replaced().to_vec()).with_in_place(shadow.in_place().clone()))
}
