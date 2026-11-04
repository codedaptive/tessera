//! `tier_matches`: the documents of one tier that match every token of a phrase.

use std::collections::HashSet;

use corpus_kit::engine::BM25Weighting;

use super::tier_index::TierIndex;

/// The item ids in `tier` that hold, for every list in `term_lists`, at least one of its terms. Each list's
/// `query_pairs` feeds an `exhaustive_scan` with no result limit, so every posting counts even when its impact is
/// zero. The lists' match sets are intersected; no lists or a list with no known terms matches nothing. Stale ids
/// are the caller's to drop.
pub(super) fn tier_matches(tier: &TierIndex, term_lists: &[Vec<String>]) -> HashSet<String> {
    let mut matched: Option<HashSet<String>> = None;
    for terms in term_lists {
        let pairs = BM25Weighting::query_pairs(terms, &tier.terms);
        let ids: HashSet<String> = tier
            .index
            .exhaustive_scan(&pairs, usize::MAX)
            .into_iter()
            .map(|hit| hit.item_id)
            .collect();
        let next = match matched {
            None => ids,
            Some(so_far) => so_far.into_iter().filter(|id| ids.contains(id)).collect(),
        };
        if next.is_empty() {
            return next;
        }
        matched = Some(next);
    }
    matched.unwrap_or_default()
}
