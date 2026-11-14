//! `visible_base_references`: the base rows of one reference key that an overlay does not hide.

use ::shared::UnresolvedReference;

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

/// The base's references with `key`'s columns that `shadow` does not hide, in the base's `references_from` order:
/// every identical duplicate of the key (S-120), or none.
pub(in crate::database) fn visible_base_references(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    key: &ReferenceKey,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    Ok(base
        .references_from(&key.from_node_id, &[key.reference_kind])?
        .into_iter()
        .filter(|reference| ReferenceKey::from(reference) == *key && !shadow.hides_reference(reference))
        .collect())
}
