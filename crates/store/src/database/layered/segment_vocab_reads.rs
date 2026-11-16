//! `SegmentVocabReads`: the segment vocabulary, read through a layer.

use crate::database::base::store_error::StoreError;

/// The segment vocabulary read (S-167), a read of its own: deliberately not part of `IndexRead` or `CatalogReads`,
/// so implementers of those outside this crate (sync's fake index) are not broken by it. `Store` answers its own
/// table; `LayeredStore` answers the union of its base's and its overlay's.
pub trait SegmentVocabReads {
    /// At most `limit` `(segment, name)` pairs after `after`, in `(segment, name)` order; see
    /// `Store::name_segment_vocab_after`.
    fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, StoreError>;
}
