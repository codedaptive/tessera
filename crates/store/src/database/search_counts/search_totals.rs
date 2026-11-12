//! `SearchTotals`: a layer's BM25 collection totals.

/// The collection side of BM25 on one layer, net of the files a layer above it holds: `documents` is how many live
/// nodes it has (FTS5's `xRowCount`), `tokens` the sum of their token counts (`xColumnTotalSize(-1)`). Counts, not
/// an average, so layers' totals add up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchTotals {
    /// Live nodes.
    pub documents: u64,
    /// Their tokens, repeats included.
    pub tokens: u64,
}
