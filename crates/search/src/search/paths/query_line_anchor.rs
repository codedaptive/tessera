//! `QueryLineAnchor`: a line span a query anchored to a pinned file (the fork's query-paths.ts).

/// Lines `start..=end` (1-based, `start <= end`) of `file`, from `compiler.py:776`, `foo.ts:12-40`,
/// `foo.ts#L88-L120`, or prose next to a path (`lines 900-1003`). Kept only for a span that resolved to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryLineAnchor {
    pub file: String,
    pub start: u32,
    pub end: u32,
}
