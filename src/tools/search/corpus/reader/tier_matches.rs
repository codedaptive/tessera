//! `tier_matches`: the documents of one tier that match every token of a phrase.

use std::collections::HashSet;

use corpus_kit::engine::Algorithm;

use super::tier_index::TierIndex;
use crate::tools::search::corpus::match_parameters::MATCH_PARAMETERS;

/// The item ids in `tier` that hold, for every list in `term_lists`, at least one of its terms: one `top_k` per list
/// (a document matches a list when it holds any of the list's terms), intersected. `k` is the tier's whole document
/// count, so `top_k` returns every document with a posting, and padding (`pads_for`) keeps every posting's impact
/// above 0, so every posting is one `top_k` returns. Stale ids are the caller's to drop.
pub(super) fn tier_matches(tier: &TierIndex, term_lists: &[Vec<String>]) -> HashSet<String> {
    let k = tier.documents.max(1);
    let mut matched: Option<HashSet<String>> = None;
    for terms in term_lists {
        let hits = tier
            .store
            .top_k(terms, k, MATCH_PARAMETERS, Algorithm::Wand);
        let ids: HashSet<String> = hits.into_iter().map(|hit| hit.item_id).collect();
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
