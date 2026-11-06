//! `QuerySetAsideMatch`: files a span matched but did not pin (the fork's query-paths.ts).

/// The files `span` (as the query wrote it, normalized) matched that define none of the symbols the query names,
/// while other matches do; surfaced so a set-aside file is visible, not silently dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuerySetAsideMatch {
    pub span: String,
    pub files: Vec<String>,
}
