//! `unique_nodes`: a node list with one node per id.

use std::collections::HashMap;

use crate::shared::Node;

/// `nodes` with each id once, the last node given for an id in place of the earlier ones (a later node replaces an
/// earlier one, as a write to the store does), in the order of each id's first appearance.
pub(super) fn unique_nodes(nodes: &[Node]) -> Vec<&Node> {
    let mut slot: HashMap<&str, usize> = HashMap::with_capacity(nodes.len());
    let mut unique: Vec<&Node> = Vec::with_capacity(nodes.len());
    for node in nodes {
        match slot.get(node.id.as_str()) {
            Some(&at) => unique[at] = node,
            None => {
                slot.insert(node.id.as_str(), unique.len());
                unique.push(node);
            }
        }
    }
    unique
}
