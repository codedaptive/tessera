//! `fuzzy_candidates`: the fork's `searchNodesFuzzy` (queries.ts:1985-2050), over the node catalog.

use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::node_catalog::NodeCatalog;
use super::fuzzy_candidate_page::fuzzy_candidate_page;

/// The last fallback, when FTS and LIKE found nothing: names within a small edit distance of `text`, lowercased on
/// both sides (2 for a `text` over 4 UTF-16 units, else 1; `bounded_edit_distance`). The distinct names are tried in
/// byte order and kept in a stable sort by distance; without field filters only the first `max(limit * 2, 50)` are
/// looked up, with them every one whose name passes `name:`. Each name gives at most 5 of its nodes that pass
/// `filters`, in row order, scored `1 / (1 + distance)`, until `limit` nodes are found. No offset, as in the fork.
pub fn fuzzy_candidates(
    catalog: &NodeCatalog,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
) -> Vec<Candidate> {
    fuzzy_candidate_page(catalog, text, filters, || (limit * 2).max(50), limit)
}
