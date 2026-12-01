//! `merged_node_row_ids`: the merged view's node row ids, as its node catalog numbers them.

use std::collections::HashMap;

use super::encode::encode;
use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

/// `(layered row id, node id)` for each node of `ids` the stack shows, with the row id `merged_catalog_after` gives it:
/// - a base node `shadow` does not hide keeps the base's id, also when an overlay node replaces it
///   (`ShadowedReads::replaces_node`), as a single index's node write keeps the row id of a stored id;
/// - an overlay node that replaces no base row is `encode(depth, local)`: above every base id, as a single index
///   numbers a node inserted later (one written again after its file was deleted included).
///
/// No pin check: the caller made `shadow` with `shadowed_reads`, which ran it. In no particular order.
pub(in crate::database) fn merged_node_row_ids(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    ids: &[&str],
) -> Result<Vec<(i64, String)>, StoreError> {
    let mut found: HashMap<String, i64> = layer
        .base
        .node_row_ids(ids)?
        .into_iter()
        .filter(|(_, id)| !shadow.hides_node(id))
        .map(|(row_id, id)| (id, row_id))
        .collect();
    for (local, id) in layer.overlay.node_row_ids(ids)? {
        if !(shadow.replaces_node(&id) && found.contains_key(&id)) {
            found.insert(id, encode(layer.depth, local));
        }
    }
    Ok(found.into_iter().map(|(id, row_id)| (row_id, id)).collect())
}
