//! `merged_edges`: one read's edges across a base and its overlay.

use ::shared::Edge;

use super::merged_by_edge_key::merged_by_edge_key;
use super::shadowed_reads::ShadowedReads;

/// The base's `base` edges `shadow` does not hide, then the overlay's `overlay` edges whose key is not among them
/// (`merged_by_edge_key`): an edge both layers hold answers once, as the base's. `base` and `overlay` must be the same
/// read of each layer. Each layer's order is kept; the caller orders the whole.
pub(in crate::database) fn merged_edges(shadow: &ShadowedReads, base: Vec<Edge>, overlay: Vec<Edge>) -> Vec<Edge> {
    merged_by_edge_key(shadow, base, overlay, |edge| edge)
}
