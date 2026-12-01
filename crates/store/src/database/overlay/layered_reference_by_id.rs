//! `layered_reference_by_id`: the reference a layer's merged view shows under one layered row id.

use ::shared::UnresolvedReference;

use super::belongs_to_base::belongs_to_base;
use super::decode::decode;
use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

/// The reference `layer`'s merged view shows under `id`, as `references_from` numbers it, with `shadow` as what the
/// overlay hides (`shadowed_reads` for a read, `write_shadow` for a write):
/// - an id an in-place overlay row answers as (`ShadowedReads::in_place_local`) is that overlay row;
/// - else a base id is the base's reference of that id while `shadow` does not hide it;
/// - else an id of `layer`'s own depth is the overlay row `decode(id).1`, unless that row answers in place under a
///   base id, so this id names nothing.
///
/// An overlay row answers with `row_id` set to `id`. Any other id, or a row neither layer shows, is `None`.
pub(in crate::database) fn layered_reference_by_id(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    id: i64,
) -> Result<Option<UnresolvedReference>, StoreError> {
    if let Some(local) = shadow.in_place_local(id) {
        return overlay_row(layer, local, id);
    }
    if belongs_to_base(layer.depth, id) {
        return Ok(layer.base.reference_by_row_id(id)?.filter(|reference| !shadow.hides_reference(reference)));
    }
    let (depth, local) = decode(id);
    if depth != layer.depth || shadow.in_place.contains_key(&local) {
        return Ok(None);
    }
    overlay_row(layer, local, id)
}

/// The overlay's row `local`, answered under the layered id `id`.
fn overlay_row(layer: &LayeredStore, local: i64, id: i64) -> Result<Option<UnresolvedReference>, StoreError> {
    Ok(layer.overlay.reference_by_row_id(local)?.map(|reference| UnresolvedReference { row_id: Some(id), ..reference }))
}
