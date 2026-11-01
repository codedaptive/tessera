//! `fts_candidates`: the fork's `searchNodesFTS` (queries.ts:2140-2218), on the search sidecar and the store.

use std::collections::BTreeSet;

use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::node_catalog::NodeCatalog;
use crate::shared::Node;
use crate::store::Store;
use crate::tools::search::corpus::SearchReader;
use crate::tools::search::query::fts_phrases;
use crate::tools::search::rank::{
    fts5_bm25, phrase_column_instances, Fts5PhraseInRow, FORK_BM25_WEIGHTS,
};
use crate::tools::search::tokenize::{fts_tokens, FtsToken};

/// The rows FTS5 returns for the fork's `"term"* OR "term"* ...` query over `text`, with `|bm25(nodes_fts, 0, 20,
/// 5, 1, 2)|` as each one's score.
///
/// The phrases are `fts_phrases(text)`, each tokenized as FTS5 does (`fts_tokens`), its last token a prefix; none
/// means no FTS query (empty). A phrase whose text has no tokens (`->`) matches nothing and adds nothing, as FTS5
/// does (the oracle's R4 probe). The sidecar offers the nodes holding every token of a phrase
/// (`SearchReader::phrase_matches`); each offered node is read from the store (`nodes_by_ids`; one the store no
/// longer has is dropped) and its five columns tokenized again, which settles adjacency per column and gives the
/// instance counts. Every node holding at least one phrase is a match; a phrase's match count, the sidecar's corpus
/// totals and the node's token count give FTS5's bm25 exactly (`fts5_bm25`).
///
/// Ordered by bm25 (most negative first), then row order (the catalog's); then `filters`, then `offset`, then at
/// most `max(limit * 5, 100)`, the fork's over-fetch for the rescoring. A node the catalog does not hold (written
/// after the catalog's revision) is left out.
pub fn fts_candidates(
    store: &Store,
    catalog: &NodeCatalog,
    reader: &mut SearchReader,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
    offset: usize,
) -> Result<Vec<Candidate>, String> {
    let phrases: Vec<Vec<FtsToken>> = fts_phrases(text)
        .iter()
        .map(|term| fts_tokens(term))
        .collect();
    if phrases.is_empty() {
        return Ok(Vec::new());
    }
    let mut offered: BTreeSet<String> = BTreeSet::new();
    for phrase in phrases.iter().filter(|p| !p.is_empty()) {
        let tokens: Vec<String> = phrase.iter().map(|t| t.text.clone()).collect();
        offered.extend(reader.phrase_matches(&tokens, true)?.ids);
    }
    let ids: Vec<&str> = offered.iter().map(String::as_str).collect();
    let nodes = store
        .nodes_by_ids(&ids)
        .map_err(|err| format!("search: reading FTS candidates: {err}"))?;
    let matched: Vec<(Node, Vec<Vec<u32>>, i64)> = nodes
        .into_iter()
        .filter_map(|node| {
            let columns = node_columns(&node);
            let instances: Vec<Vec<u32>> = phrases
                .iter()
                .map(|p| phrase_column_instances(&columns, p, true))
                .collect();
            let hit = instances.iter().flatten().any(|&n| n > 0);
            let tokens = columns.iter().map(|c| c.len() as i64).sum();
            hit.then_some((node, instances, tokens))
        })
        .collect();
    let rows_matching: Vec<i64> = (0..phrases.len())
        .map(|p| {
            let in_row = |m: &&(Node, Vec<Vec<u32>>, i64)| m.1[p].iter().any(|&n| n > 0);
            matched.iter().filter(in_row).count() as i64
        })
        .collect();
    let corpus = reader.corpus_stats()?;
    let mut scored: Vec<(f64, i64, String)> = Vec::new();
    for (node, instances, tokens) in matched {
        let Some(&at) = catalog.by_id.get(&node.id) else {
            continue;
        };
        if !filters.admits(node.kind, node.language, &node.name, &node.file_path) {
            continue;
        }
        let in_row: Vec<Fts5PhraseInRow> = instances
            .into_iter()
            .zip(&rows_matching)
            .map(|(column_instances, &rows_matching)| Fts5PhraseInRow {
                rows_matching,
                column_instances,
            })
            .collect();
        let bm25 = fts5_bm25(&corpus, &in_row, tokens, &FORK_BM25_WEIGHTS);
        scored.push((bm25, catalog.rows[at].row_id, node.id));
    }
    scored.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    Ok(scored
        .into_iter()
        .skip(offset)
        .take((limit * 5).max(100))
        .map(|(bm25, _, id)| Candidate {
            id,
            score: bm25.abs(),
        })
        .collect())
}

/// The node's `nodes_fts` columns, tokenized: id, name, qualified name, docstring, signature.
fn node_columns(node: &Node) -> Vec<Vec<FtsToken>> {
    [
        node.id.as_str(),
        node.name.as_str(),
        node.qualified_name.as_str(),
        node.docstring.as_deref().unwrap_or(""),
        node.signature.as_deref().unwrap_or(""),
    ]
    .iter()
    .map(|column| fts_tokens(column))
    .collect()
}
