//! `TierIndex`: one tier's postings as a reader holds them.

use std::collections::HashMap;

use corpus_kit::engine::InvertedIndex;

/// An in-memory snapshot of a base or delta tier, loaded through the Kit's `build_index`. A reader loads a new
/// snapshot when the tier's generation changes; later writes or deletion of the file do not alter this one.
pub(super) struct TierIndex {
    /// The Kit's built postings, including zero-impact postings.
    pub(super) index: InvertedIndex,
    /// The term-to-id map returned with the built index.
    pub(super) terms: HashMap<String, u32>,
    /// The term map's keys with at least one FTS5 token, sorted ascending by UTF-8 bytes for prefix ranges.
    /// Format-1/2 padding uses the tokenless term " "; format 3 adds no padding.
    pub(super) vocabulary: Vec<String>,
}
