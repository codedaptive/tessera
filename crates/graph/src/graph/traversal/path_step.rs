//! `PathStep`: one step of a path `find_path` returns.

use ::shared::Edge;
use ::shared::Node;

/// A node on a path and the edge that led to it; the first step has no edge.
#[derive(Debug, Clone, PartialEq)]
pub struct PathStep {
    /// The node at this step.
    pub node: Node,
    /// The edge from the previous step; `None` on the first.
    pub edge: Option<Edge>,
}
