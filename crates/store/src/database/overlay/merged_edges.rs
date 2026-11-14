//! `merged_edges`: one read's edges across a base and its overlay.

use std::collections::HashSet;

use ::shared::Edge;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::EdgeKey;

/// The base's `base` edges `shadow` does not hide, then the overlay's `overlay` edges whose key is not among them:
/// the edges table keeps the first row of a key (`insert_edges`), so an edge both layers hold answers once, as the
/// base's. `base` and `overlay` must be the same read of each layer, so a shared key is in both answers. Each
/// layer's order is kept; the caller orders the whole.
pub(in crate::database) fn merged_edges(shadow: &ShadowedReads, base: Vec<Edge>, overlay: Vec<Edge>) -> Vec<Edge> {
    let mut edges: Vec<Edge> = base.into_iter().filter(|edge| !shadow.hides_edge(edge)).collect();
    let visible: HashSet<EdgeKey> = edges.iter().map(EdgeKey::from).collect();
    edges.extend(overlay.into_iter().filter(|edge| !visible.contains(&EdgeKey::from(edge))));
    edges
}
