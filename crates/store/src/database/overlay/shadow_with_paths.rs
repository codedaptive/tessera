//! `shadow_with_paths`: an overlay's shadow once it also hides more paths.

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

/// `shadow` with `content` content-shadowed and `stat` shadowed as stat paths: what the overlay hides once a write in
/// progress has tombstoned those paths or written their `files` rows. A path of `content` it did not content-shadow
/// yet (newly shadowed, or a stat path until now) has its base nodes hidden from then on (a replaced node at one of
/// them is hidden by its path from then on). A path of `stat` it did not shadow yet becomes a stat path, its base
/// content left visible; one it already shadows keeps what it was. A write decides which base rows its later steps
/// see by it, inside one overlay transaction, before the overlay's tables say so.
pub(in crate::database) fn shadow_with_paths(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    content: &[&str],
    stat: &[&str],
) -> Result<ShadowedReads, StoreError> {
    let mut shadowed = shadow.paths.clone();
    let mut stat_paths = shadow.stat_paths.clone();
    let mut nodes = shadow.nodes.clone();
    for path in content {
        let was_stat = stat_paths.remove(*path);
        if shadowed.insert((*path).to_string()) || was_stat {
            nodes.extend(base.nodes_by_file(path)?);
        }
    }
    for path in stat {
        if shadowed.insert((*path).to_string()) {
            stat_paths.insert((*path).to_string());
        }
    }
    let wider = ShadowedReads::new(shadowed, nodes, shadow.edge_overrides.clone(), shadow.reference_overrides.clone());
    Ok(wider
        .with_stat_paths(stat_paths)
        .with_replaced(shadow.replaced.clone())
        .with_in_place(shadow.in_place.clone()))
}
