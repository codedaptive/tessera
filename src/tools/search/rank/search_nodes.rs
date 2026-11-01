//! `search_nodes`: the fork's `searchNodes` (queries.ts:1777-1907) on the store, its node catalog and the search
//! sidecar.

use std::collections::HashMap;

use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::exact_name_supplement::exact_name_supplement;
use super::field_filters_can_match::field_filters_can_match;
use super::filter_only_candidates::filter_only_candidates;
use super::fts_candidates::fts_candidates;
use super::fuzzy_candidates::fuzzy_candidates;
use super::like_candidates::like_candidates;
use super::node_catalog::NodeCatalog;
use super::search_options::SearchOptions;
use super::search_result::SearchResult;
use crate::shared::Node;
use crate::store::Store;
use crate::tools::search::corpus::SearchReader;
use crate::tools::search::js_length;
use crate::tools::search::query::{field_filters_of, parse_query, passes_field_filters};
use crate::tools::search::scoring::{search_score, PathRelevanceQuery};

/// Search the nodes for `query` as the fork does, in its order (design note section 1):
/// 1. bring `catalog` up to the store (`NodeCatalog::refresh`); parse the query (`parse_query`), its kinds and
///    languages joining the options'; answer nothing when the `path:`/`name:` filters can match no node;
/// 2. the first candidate source that finds anything: FTS for a non-empty text (`fts_candidates`; skipped without a
///    sidecar, which is the fork with FTS5 unavailable), filter-only for an empty one (`limit * 5` of them); then
///    LIKE for a text of 2+ UTF-16 units, then fuzzy for 3+;
/// 3. the exact-name supplement, when there are candidates and the query is not empty;
/// 4. the nodes read from the store (one the store no longer holds is dropped), the field filters again;
/// 5. when the query is not empty, each rescored (`search_score`, with the text, or the raw query when the text is
///    empty), sorted by score descending (stable) and cut to `limit`. An empty query keeps the filter-only order and
///    length, as the fork does.
///
/// Any failure inside the FTS source (the sidecar was discarded or cannot be read, or the store read of its
/// candidates failed) gives no FTS candidates, as the fork's caught FTS error does, and drops the reader from
/// `reader` so that the caller opens a new one; the error is not returned. Only a failed catalog refresh or a failed
/// read of the final hits is an error.
pub fn search_nodes(
    store: &Store,
    catalog: &mut NodeCatalog,
    reader: &mut Option<SearchReader>,
    query: &str,
    options: &SearchOptions,
) -> Result<Vec<SearchResult>, String> {
    catalog.refresh(store)?;
    let parsed = parse_query(query);
    let filters = CandidateFilters {
        kinds: union(&options.kinds, &parsed.kinds),
        languages: union(&options.languages, &parsed.languages),
        fields: field_filters_of(&parsed),
    };
    if let Some(fields) = &filters.fields {
        if !field_filters_can_match(catalog, fields) {
            return Ok(Vec::new());
        }
    }
    let text = parsed.text.as_str();
    let (limit, offset) = (options.limit, options.offset);
    let mut candidates = if text.is_empty() {
        filter_only_candidates(catalog, &filters, limit * 5, offset)
    } else {
        let found = reader
            .as_mut()
            .map(|sidecar| fts_candidates(store, catalog, sidecar, text, &filters, limit, offset));
        match found {
            Some(Ok(found)) => found,
            Some(Err(_)) => {
                *reader = None;
                Vec::new()
            }
            None => Vec::new(),
        }
    };
    if candidates.is_empty() && js_length(text) >= 2 {
        candidates = like_candidates(catalog, text, &filters, limit, offset);
    }
    if candidates.is_empty() && js_length(text) >= 3 {
        candidates = fuzzy_candidates(catalog, text, &filters, limit);
    }
    if !query.is_empty() {
        exact_name_supplement(catalog, query, &filters, &mut candidates);
    }
    let mut results = with_nodes(store, candidates)?;
    if let Some(fields) = &filters.fields {
        results.retain(|r| passes_field_filters(&r.node.name, &r.node.file_path, fields));
    }
    if results.is_empty() || query.is_empty() {
        return Ok(results);
    }
    let scoring_query = if text.is_empty() { query } else { text };
    let path_query = PathRelevanceQuery::new(scoring_query, options.project_name_tokens.as_ref());
    for result in &mut results {
        let deprioritized = options
            .deprioritized
            .as_ref()
            .is_some_and(|is| is(&result.node.file_path));
        result.score = search_score(
            result.score,
            &result.node,
            scoring_query,
            &path_query,
            deprioritized,
        );
    }
    results.sort_by(|a, b| b.score.total_cmp(&a.score));
    results.truncate(limit);
    Ok(results)
}

/// `a` then the items of `b` not in it (the fork's `new Set([...a, ...b])`).
fn union<T: PartialEq + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = a.to_vec();
    for item in b {
        if !out.contains(item) {
            out.push(item.clone());
        }
    }
    out
}

/// The candidates' nodes in candidate order, read in one batch; a candidate whose node is gone is dropped.
fn with_nodes(store: &Store, candidates: Vec<Candidate>) -> Result<Vec<SearchResult>, String> {
    let ids: Vec<&str> = candidates.iter().map(|c| c.id.as_str()).collect();
    let mut nodes: HashMap<String, Node> = store
        .nodes_by_ids(&ids)
        .map_err(|err| format!("search: reading the hits: {err}"))?
        .into_iter()
        .map(|node| (node.id.clone(), node))
        .collect();
    Ok(candidates
        .into_iter()
        .filter_map(|c| {
            nodes.remove(&c.id).map(|node| SearchResult {
                node,
                score: c.score,
            })
        })
        .collect())
}
