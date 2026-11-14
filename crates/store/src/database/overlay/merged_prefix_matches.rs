//! `merged_prefix_matches`: `nodes_by_name_prefix` across a base and its overlay.

use ::shared::Node;

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// `nodes_by_name_prefix` over the stack: at most `limit` nodes, by name, ties base rows first. The base is asked
/// for `limit` plus every base node row the overlay hides, so after those are dropped it still holds the first
/// `limit` it can show; the overlay for `limit`. Never fewer rows than one index holding the merged rows would answer.
pub(in crate::database) fn merged_prefix_matches(
    shadow: &ShadowedReads,
    base: &dyn OverlayBase,
    overlay: &Store,
    prefix: &str,
    limit: usize,
) -> Result<Vec<Node>, StoreError> {
    let wanted = limit.saturating_add(shadow.nodes().len() + shadow.replaced().len());
    let mut nodes: Vec<Node> = base
        .nodes_by_name_prefix(prefix, wanted)?
        .into_iter()
        .filter(|node| !shadow.hides_node_row(&node.id))
        .collect();
    nodes.extend(overlay.nodes_by_name_prefix(prefix, limit)?);
    nodes.sort_by(|a, b| a.name.cmp(&b.name));
    nodes.truncate(limit);
    Ok(nodes)
}
