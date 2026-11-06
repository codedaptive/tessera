//! `NeighbourSide`: which neighbours a callers or callees answer lists.

/// The callers of a symbol (incoming call-like edges) or its callees (outgoing ones).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NeighbourSide {
    /// `codegraph_callers`.
    Callers,
    /// `codegraph_callees`.
    Callees,
}
