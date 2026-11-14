//! `parked_base_references`: every parked reference the base shows through an overlay.

use std::collections::HashSet;

use ::shared::UnresolvedReference;

use super::every_reference_kind::every_reference_kind;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

/// Rows read per page of the base's node catalog and pending references.
const PAGE: usize = 1000;

/// The base's references that `shadow` does not hide and that are parked, each with its row id, in node catalog
/// order. `IndexRead` has no read of parked references, so they are found as every node's references
/// (`node_catalog_after`, then `references_from` of each node) less the pending ones (`pending_references_after`):
/// a whole pass over the base, for the requeues, which act on the merged view. A reference from an id that is not a
/// node is not found.
pub(in crate::database) fn parked_base_references(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let mut pending = HashSet::new();
    let mut after = 0;
    loop {
        let page = base.pending_references_after(after, PAGE, None)?;
        let Some(last) = page.last().and_then(|reference| reference.row_id) else { break };
        after = last;
        pending.extend(page.into_iter().filter_map(|reference| reference.row_id));
    }
    let kinds = every_reference_kind();
    let mut parked = Vec::new();
    let mut after = 0;
    loop {
        let page = base.node_catalog_after(after, PAGE)?;
        let Some(last) = page.last() else { break };
        after = last.row_id;
        for node in &page {
            parked.extend(base.references_from(&node.id, &kinds)?.into_iter().filter(|reference| {
                !shadow.hides_reference(reference) && !reference.row_id.is_some_and(|id| pending.contains(&id))
            }));
        }
    }
    Ok(parked)
}
