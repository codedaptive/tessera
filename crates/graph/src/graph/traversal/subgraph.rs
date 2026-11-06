//! `Subgraph`: the nodes and edges a traversal collected.

use std::collections::HashMap;

use ::shared::Edge;
use ::shared::Node;

/// What a traversal returns: nodes unique by id in the order first collected (the fork's `Map<string, Node>`),
/// the edges in the order collected, and the start ids.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Subgraph {
    pub(super) nodes: Vec<Node>,
    pub(super) index: HashMap<String, usize>,
    /// Edges collected, in order.
    pub edges: Vec<Edge>,
    /// The ids the traversal started from; empty when the start node does not exist.
    pub roots: Vec<String>,
}
