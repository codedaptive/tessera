//! `pads_for`: how many padding documents a tier needs.

/// Padding documents for a tier of `documents` real ones: `documents / 100 + 1`.
///
/// The Kit's idf is `ln(1 + (n − df + ½)/(df + ½))` over its `n` documents, and a posting whose impact rounds to 0
/// is never returned (docs/MOOT-KIT-ISSUES.md item 11): a term in nearly every document (risk R7) would match
/// nothing. Padding documents carry only `pad_item`'s term, so `df ≤ documents` and `n = documents + pads`; with
/// `pads > documents/100` the idf is above `ln(1.01) ≈ 0.00995`, which `MATCH_PARAMETERS` turns into an impact of at
/// least 1 (0.995 × 100 rounds to 1). So every posting of every real term is returned and no scan of `search_docs`
/// is needed.
pub(super) fn pads_for(documents: i64) -> i64 {
    documents.max(0) / 100 + 1
}
