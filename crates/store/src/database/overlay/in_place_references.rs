//! `in_place_references`: the overlay references that answer at an overridden base reference's position.

use std::collections::HashMap;

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::writes::reference_key_rows::reference_key_rows;
use crate::row::unresolved_reference_from_row;

/// For each key `shadow` overrides that `overlay` also holds rows of, the overlay's rows of the key, in row id
/// order, paired with the base's rows of the key that only the override hides, in row id order: each overlay row
/// id mapped to its base row's id. A single index parks or requeues a reference in place, keeping its row, and the
/// overlay writes such a change as the changed row beside the override, so the stack answers that row at the base
/// row's position, with the base row's id. Identical duplicates of a key pair off in order; an overlay row beyond
/// the base's rows keeps its own position, and a base row beyond the overlay's is plainly hidden. Keyed by
/// `ReferenceKey`, never by naming a row across layers by its id.
pub(in crate::database) fn in_place_references(
    overlay: &Store,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
) -> Result<HashMap<i64, i64>, StoreError> {
    let order = ascending("unresolved_refs", &["id"]);
    let mut in_place = HashMap::new();
    for key in shadow.reference_overrides() {
        let rows = overlay.rows();
        let own =
            query_mapped(rows.as_ref(), "unresolved_refs", Some(&reference_key_rows(key)), &order, None, unresolved_reference_from_row)?;
        if own.is_empty() {
            continue;
        }
        let replaced = base
            .references_from(&key.from_node_id, &[key.reference_kind])?
            .into_iter()
            .filter(|reference| ReferenceKey::from(reference) == *key && !shadow.hides_node(&reference.from_node_id));
        for (row, base_row) in own.iter().zip(replaced) {
            if let (Some(local), Some(id)) = (row.row_id, base_row.row_id) {
                in_place.insert(local, id);
            }
        }
    }
    Ok(in_place)
}
