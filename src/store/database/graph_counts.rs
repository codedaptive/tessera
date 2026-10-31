//! `GraphCounts`: how many rows the index holds.

/// The sizes of the index (the counts of the fork's `getStats` and `getUnresolvedReferencesCount`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GraphCounts {
    /// Nodes.
    pub nodes: usize,
    /// Edges.
    pub edges: usize,
    /// File records.
    pub files: usize,
    /// Unresolved references still pending (not parked as failed).
    pub pending_references: usize,
}
