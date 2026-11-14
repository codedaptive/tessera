//! `visible_base_edge_keys`: the keys of the base edges out of some nodes that an overlay does not hide.

use std::collections::{BTreeSet, HashSet};

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

/// The keys of the base's edges out of any of `sources` (every kind) that `shadow` does not hide: the edges a merged
/// read shows from the base. A key's source is its edge's, so the keys a write names are all among the edges out of
/// those keys' sources; one base read answers them all.
pub(in crate::database) fn visible_base_edge_keys<'a>(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    sources: impl IntoIterator<Item = &'a str>,
) -> Result<HashSet<EdgeKey>, StoreError> {
    let sources: Vec<&str> = sources.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
    if sources.is_empty() {
        return Ok(HashSet::new());
    }
    Ok(base
        .edges_out_of(&sources, &[])?
        .iter()
        .filter(|edge| !shadow.hides_edge(edge))
        .map(EdgeKey::from)
        .collect())
}
