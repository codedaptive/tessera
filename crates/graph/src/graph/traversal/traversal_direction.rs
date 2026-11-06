//! `TraversalDirection`: which way a traversal follows edges.

/// Which edges a traversal follows from each node: out of it, into it, or both (outgoing first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TraversalDirection {
    /// Edges whose source is the node.
    #[default]
    Outgoing,
    /// Edges whose target is the node.
    Incoming,
    /// Both, outgoing edges before incoming ones.
    Both,
}
