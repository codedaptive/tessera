//! `layered_edge_by_id`: the edge a layer's merged view shows under one layered row id.

use ::shared::Edge;

use super::belongs_to_base::belongs_to_base;
use super::decode::decode;
use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_edge_keys::visible_base_edge_keys;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

/// The edge `layer`'s merged view shows under `id`, with `shadow` as what the overlay hides (`shadowed_reads` for a
/// read, `write_shadow` for a write). A base id is the base's edge of that id while `shadow` does not hide it. An id
/// of `layer`'s own depth is the overlay row `decode(id).1` while no visible base edge has its key: such an edge
/// answers under the base's id (`merged_edges`). Any other id, or a row neither layer shows, is `None`.
pub(in crate::database) fn layered_edge_by_id(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    id: i64,
) -> Result<Option<Edge>, StoreError> {
    if belongs_to_base(layer.depth, id) {
        return Ok(layer.base.edge_by_row_id(id)?.filter(|edge| !shadow.hides_edge(edge)));
    }
    let (depth, local) = decode(id);
    if depth != layer.depth {
        return Ok(None);
    }
    let Some(edge) = layer.overlay.edge_by_row_id(local)? else { return Ok(None) };
    let visible = visible_base_edge_keys(&*layer.base, shadow, [edge.source.as_str()])?;
    Ok((!visible.contains(&EdgeKey::from(&edge))).then_some(edge))
}
