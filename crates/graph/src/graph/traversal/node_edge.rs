//! `NodeEdge`: a node reached and the edge that reached it.

use ::shared::Edge;
use ::shared::Node;

/// A caller, callee or usage: the node at the far end of `edge`.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeEdge {
    /// The node reached.
    pub node: Node,
    /// The edge it was reached through.
    pub edge: Edge,
}
