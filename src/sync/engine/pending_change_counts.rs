//! `PendingChangeCounts`: how far a tree on disk has moved from its index.

/// The fork's `PendingChangeCounts` (`src/mcp/index-freshness.ts`): a status full-scan difference against the index.
/// Discovered files whose reads fail are skipped, even if lost since discovery; this is not per-path reconciliation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PendingChangeCounts {
    /// Discovered, successfully read indexable files that the index does not hold.
    pub added: usize,
    /// Discovered, successfully read indexable files whose extraction-text hash differs from the indexed hash.
    pub modified: usize,
    /// Indexed files absent from discovery, or discovered files read successfully but no longer text to index.
    pub removed: usize,
}
