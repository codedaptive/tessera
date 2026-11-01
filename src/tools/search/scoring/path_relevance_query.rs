//! `PathRelevanceQuery`: the query half of the fork's `scorePathRelevance` (query-utils.ts:239-292), prepared once
//! and used for every candidate path (the fork keeps the last 8 in a cache, #2620; here the caller holds it).

/// A query split for path scoring: each scored word's sub-terms with how often the word occurs, and whether the
/// query is about tests. Made by `PathRelevanceQuery::new`, used by `score`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathRelevanceQuery {
    /// The query has no words at all: every path scores 0.
    pub(super) empty: bool,
    /// Per group of words with the same sub-terms: those sub-terms and the number of words in the group.
    pub(super) words: Vec<(Vec<String>, i32)>,
    /// The lowercased query contains `test` or `spec`.
    pub(super) is_test_query: bool,
}
