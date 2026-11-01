//! `TierIndex`: one tier's postings as a reader holds them.

use corpus_kit::engine::InvertedIndexStore;

/// A read-only Kit store on a base or delta file, with the documents it held when opened (padding included), the
/// `k` that makes `top_k` return every match.
pub(super) struct TierIndex {
    /// The Kit's store; it caches the whole built index from its first query on and never sees later writes
    /// (docs/MOOT-KIT-ISSUES.md item 5), so a reader opens a new one when the tier's generation changes.
    pub(super) store: InvertedIndexStore,
    /// The Kit's document count at open.
    pub(super) documents: usize,
}
