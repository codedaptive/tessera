//! A definition group and its ordered, deduplicated traversal results.

use crate::shared::{Edge, Node};

#[derive(Default)]
pub(super) struct CollectedDefinition {
    pub group: Vec<Node>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}
