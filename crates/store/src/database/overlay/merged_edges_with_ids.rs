//! `merged_edges_with_ids`: one read's edges across a base and its overlay, with layered row ids.

use ::shared::Edge;

use super::encode::encode;
use super::merged_by_edge_key::merged_by_edge_key;
use super::shadowed_reads::ShadowedReads;

/// `merged_edges`' rule over edges with row ids (`merged_by_edge_key`): the `base` edges `shadow` does not hide, with
/// their ids unchanged, then the `overlay` edges whose key no visible base edge has, each overlay row id `local` turned
/// into the layer's id `encode(depth, local)`. `depth` is the overlay's depth; `base` holds ids in the base's own
/// layered space and `overlay` the overlay file's row ids. `base` and `overlay` must be the same read of each layer,
/// so a shared key is in both answers. Each layer's order is kept.
pub(in crate::database) fn merged_edges_with_ids(
    shadow: &ShadowedReads,
    depth: u32,
    base: Vec<(i64, Edge)>,
    overlay: Vec<(i64, Edge)>,
) -> Vec<(i64, Edge)> {
    let overlay = overlay.into_iter().map(|(local, edge)| (encode(depth, local), edge)).collect();
    merged_by_edge_key(shadow, base, overlay, |(_, edge)| edge)
}
