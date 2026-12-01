//! `in_place_references`: the overlay references that answer at an overridden base reference's position.

use std::collections::HashMap;

use super::in_place_pairs::in_place_pairs;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// For each key `shadow` overrides, the overlay's copies of the key's base rows paired with the base rows they were
/// copied from (`in_place_pairs`, by each copy's recorded ordinal): each copy's overlay row id mapped to its base
/// row's id. A single index parks, requeues or deletes a reference in place, keeping its row's id, and the overlay
/// makes such a change on a copy of the base row beside the override, so the stack answers the copy at the base
/// row's position, with the base row's id. Each identical duplicate of a key has its own copy and its own ordinal;
/// an overlay row that is not a copy keeps its own id, and a base row whose copy is gone is plainly hidden. Keyed by
/// `ReferenceKey` and ordinal, never by naming a row across layers by its id.
pub(in crate::database) fn in_place_references(
    overlay: &Store,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
) -> Result<HashMap<i64, i64>, StoreError> {
    let rows = overlay.rows();
    let mut in_place = HashMap::new();
    for key in &shadow.reference_overrides {
        in_place.extend(in_place_pairs(rows.as_ref(), base, shadow, key)?);
    }
    Ok(in_place)
}
