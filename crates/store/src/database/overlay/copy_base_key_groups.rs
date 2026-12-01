//! `copy_base_key_groups`: move every visible base row of some reference keys into the overlay, status kept.

use std::collections::HashSet;

use persistence_kit::RowStore;

use super::copy_base_references::copy_base_references;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_references::visible_base_references;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

/// On `rows` (the caller's overlay transaction), copy each of `keys`' visible base rows (`visible_base_references`,
/// in the base's order) into the overlay and hide the key (`copy_base_references`): a copy is parked when the base
/// row is failed (its id is among `base.failed_references_from_nodes` of the key's node and kind) and pending
/// otherwise, so the merged view shows the same rows, now held by the overlay. Every identical sibling gets its own
/// copy, recording its ordinal in the key's group, so each copy answers under its own base row's id; a later write to
/// one copy, deleting it included, leaves the others answering as they did (fork #1269). `keys` must not repeat a key:
/// `shadow` is what the overlay hid before the copy, so a repeat would copy the group again. Returns the rows copied.
pub(in crate::database) fn copy_base_key_groups(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    keys: &[ReferenceKey],
) -> Result<usize, StoreError> {
    let mut copied = 0;
    for key in keys {
        let visible = visible_base_references(base, shadow, key)?;
        let failed: HashSet<i64> = base
            .failed_references_from_nodes(&[key.from_node_id.as_str()], &[key.reference_kind])?
            .into_iter()
            .filter_map(|reference| reference.row_id)
            .collect();
        copied += copy_base_references(rows, &visible, |reference| {
            reference.row_id.is_some_and(|id| failed.contains(&id))
        })?;
    }
    Ok(copied)
}
