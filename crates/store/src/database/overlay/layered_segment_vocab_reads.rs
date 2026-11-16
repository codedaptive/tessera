//! `SegmentVocabReads for LayeredStore`: the segment vocabulary over a stack.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SegmentVocabReads;

/// The pin check, then the union of the base's page and the overlay's, duplicate pairs dropped, in
/// `(segment, name)` order (S-167). Each side's first `limit` pairs after `after` hold the union's first `limit`, so
/// one page of each is enough. Nothing is shadowed: the vocabulary has no file key to shadow by, and a base pair
/// whose nodes the overlay hides acts as a stale row does in the fork, which the node checks that follow drop.
impl SegmentVocabReads for LayeredStore {
    fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, StoreError> {
        self.require_current_pin()?;
        let base = self.base.name_segment_vocab_after(after, limit)?;
        let overlay = self.overlay.name_segment_vocab_after(after, limit)?;
        Ok(merge_ascending(base, overlay, limit))
    }
}

/// Two ascending lists as one ascending list of at most `limit`, a pair in both kept once. `String` and tuple order
/// is byte order, as SQLite's BINARY collation sorts each side.
fn merge_ascending(
    left: Vec<(String, String)>,
    right: Vec<(String, String)>,
    limit: usize,
) -> Vec<(String, String)> {
    let mut merged = Vec::with_capacity(limit.min(left.len() + right.len()));
    let mut left = left.into_iter().peekable();
    let mut right = right.into_iter().peekable();
    while merged.len() < limit {
        let next = match (left.peek(), right.peek()) {
            (Some(l), Some(r)) if l == r => {
                right.next();
                left.next()
            }
            (Some(l), Some(r)) if l < r => left.next(),
            (Some(_), Some(_)) | (None, Some(_)) => right.next(),
            (Some(_), None) => left.next(),
            (None, None) => None,
        };
        let Some(next) = next else { break };
        merged.push(next);
    }
    merged
}
