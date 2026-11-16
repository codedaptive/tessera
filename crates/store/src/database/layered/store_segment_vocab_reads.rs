//! `SegmentVocabReads for Store`: the segment vocabulary on a single layer.

use super::segment_vocab_reads::SegmentVocabReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// Calls the inherent method of the same name.
impl SegmentVocabReads for Store {
    fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, StoreError> {
        Store::name_segment_vocab_after(self, after, limit)
    }
}
