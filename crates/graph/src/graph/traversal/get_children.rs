//! `GraphTraverser::get_children`: the nodes a node directly contains.

use ::shared::EdgeKind;
use ::shared::Node;

use super::graph_traverser::GraphTraverser;

impl GraphTraverser<'_> {
    /// The targets of the `contains` edges of `node_id`, in edge order.
    pub fn get_children(&self, node_id: &str) -> Vec<Node> {
        let contains = self.reader.outgoing_edges(node_id, &[EdgeKind::Contains]);
        if contains.is_empty() {
            return Vec::new();
        }
        let ids: Vec<String> = contains.iter().map(|e| e.target.clone()).collect();
        let children = self.reader.nodes_by_ids(&ids);
        contains
            .iter()
            .filter_map(|e| children.get(&e.target).cloned())
            .collect()
    }
}
