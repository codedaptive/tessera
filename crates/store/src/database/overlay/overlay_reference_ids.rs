//! `overlay_reference_ids`: the overlay row each layered reference id names, base rows copied in first.

use std::collections::{HashMap, HashSet};

use persistence_kit::RowStore;

use super::belongs_to_base::belongs_to_base;
use super::copy_base_key_groups::copy_base_key_groups;
use super::decode::decode;
use super::in_place_pairs::in_place_pairs;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

/// Each of `ids` (layered reference ids, as `layer`'s merged reads hand them out) that names an overlay row or a base
/// row the merged view shows, mapped to the overlay row id a write acts on, with `shadow` as what the overlay hides
/// (`write_shadow`):
/// - an id an in-place overlay row answers as (`ShadowedReads::in_place_local`) is that overlay row;
/// - an id of `layer`'s own depth is the overlay row `decode(id).1` (whether or not a row has it), unless that row
///   answers in place under a base id;
/// - a base id the merged view shows has its key's whole visible group copied into the overlay on `rows`
///   (`copy_base_key_groups`, once per key), then is that base row's own copy (`in_place_pairs`, by the copy's
///   recorded ordinal); a row the overlay wrote itself with the same key is not a copy and keeps its own id;
/// - any other id is absent, so the write skips it as a single index skips an unknown id.
///
/// `rows` is the caller's overlay write transaction, so the copy and the write commit or roll back together. The
/// copy leaves the merged view's rows as they were; only the write that follows changes them.
pub(in crate::database) fn overlay_reference_ids(
    layer: &LayeredStore,
    rows: &dyn RowStore,
    shadow: &ShadowedReads,
    ids: &[i64],
) -> Result<HashMap<i64, i64>, StoreError> {
    let mut locals = HashMap::new();
    let mut wanted = HashSet::new();
    let mut seen = HashSet::new();
    let mut keys = Vec::new();
    for &id in ids {
        if let Some(local) = own_local(layer, shadow, id) {
            locals.insert(id, local);
            continue;
        }
        if !belongs_to_base(layer.depth, id) {
            continue;
        }
        let Some(reference) = layer.base.reference_by_row_id(id)?.filter(|row| !shadow.hides_reference(row)) else {
            continue;
        };
        wanted.insert(id);
        let key = ReferenceKey::from(&reference);
        if seen.insert(key.clone()) {
            keys.push(key);
        }
    }
    copy_base_key_groups(rows, &*layer.base, shadow, &keys)?;
    for key in &keys {
        let pairs = in_place_pairs(rows, &*layer.base, shadow, key)?;
        locals.extend(pairs.into_iter().filter(|(_, base_id)| wanted.contains(base_id)).map(|(local, id)| (id, local)));
    }
    Ok(locals)
}

/// The overlay row `id` already names: the in-place row answering as it, or this layer's own row of that id.
fn own_local(layer: &LayeredStore, shadow: &ShadowedReads, id: i64) -> Option<i64> {
    if let Some(local) = shadow.in_place_local(id) {
        return Some(local);
    }
    let (depth, local) = decode(id);
    let own = !belongs_to_base(layer.depth, id) && depth == layer.depth && !shadow.in_place.contains_key(&local);
    own.then_some(local)
}
