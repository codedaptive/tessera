//! `delete_merged_edges`: delete edges by key from the merged view of an overlay over its base.

use std::collections::HashSet;

use persistence_kit::RowStore;

use super::hide_base_edge::hide_base_edge;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_edge_keys::visible_base_edge_keys;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;

/// On `rows` (the caller's overlay transaction), what a single index's `delete_edge_rows_by_key` does to `keys`, in
/// the order given, over a base of which `shadow` hides what the overlay hides: the overlay's row of each key is
/// deleted, and a key a visible base edge has gets an `edge_overrides` row. Returns the merged edges that went: a
/// key the stack shows counts once (the stack shows one edge per key), an unknown key or a repeat of one already
/// deleted counts nothing.
pub(in crate::database) fn delete_merged_edges(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    keys: &[EdgeKey],
) -> Result<usize, StoreError> {
    let mut shown = visible_base_edge_keys(base, shadow, keys.iter().map(|key| key.source.as_str()))?;
    let mut removed = 0;
    for key in keys {
        let in_overlay = delete_edge_rows_by_key(rows, std::slice::from_ref(key))? > 0;
        let in_base = shown.remove(key);
        if in_base {
            hide_base_edge(rows, key)?;
        }
        removed += usize::from(in_overlay || in_base);
    }
    Ok(removed)
}
