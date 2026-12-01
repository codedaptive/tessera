//! `layered_edge_keys`: the keys of the edges a layer's merged view shows under some layered row ids.

use super::layered_edge_by_id::layered_edge_by_id;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

/// The `EdgeKey` of each of `ids` that names an edge `layer`'s merged view shows (`layered_edge_by_id` with
/// `shadow`), in the order given; an id naming none drops out. The merged view shows one edge per key, so the key
/// names exactly the edge the id does, and the key forms (`delete_edges_by_key`,
/// `replace_edges_by_key_with_references`) act on it.
pub(in crate::database) fn layered_edge_keys(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    ids: &[i64],
) -> Result<Vec<EdgeKey>, StoreError> {
    let mut keys = Vec::new();
    for &id in ids {
        keys.extend(layered_edge_by_id(layer, shadow, id)?.map(|edge| EdgeKey::from(&edge)));
    }
    Ok(keys)
}
