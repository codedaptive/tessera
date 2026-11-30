//! `LayeredStore::heal_segment_vocab_if_empty`: fill an empty merged segment vocabulary into the overlay.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::{CountReads, SegmentVocabReads};
use crate::database::segment_vocab::insert_name_segments::insert_name_segments;

impl LayeredStore {
    /// `Store::heal_segment_vocab_if_empty` over the stack, which the overlay write handle (`LayeredStore::into_store`)
    /// answers with. `Ok(true)` when the merged vocabulary (the union of the layers') has a row; an error from that
    /// first read answers `Ok(true)` too, as the plain heal treats its own. `Ok(false)` when the merged view holds no
    /// nodes, so there is nothing to fill it from. Otherwise the segments of every distinct name of a segmentable
    /// kind in the merged view are written into the overlay's vocabulary, one overlay write transaction per page of
    /// the merged catalog (`merged_segmentable_name_pages`), and the answer is `Ok(true)`. A read-only layer is
    /// `StoreError::ReadOnly` before any write: the plain heal's reader branch would open a writer at the overlay's
    /// path, and a sync on the handle must never do that. The base is never written: its vocabulary is the base
    /// writer's to heal.
    pub(in crate::database) fn heal_segment_vocab_if_empty(&self) -> Result<bool, StoreError> {
        if SegmentVocabReads::name_segment_vocab_after(self, None, 1).map_or(true, |rows| !rows.is_empty()) {
            return Ok(true);
        }
        if CountReads::counts(self)?.nodes == 0 {
            return Ok(false);
        }
        self.overlay.require_writer()?;
        self.merged_segmentable_name_pages(|names| {
            self.overlay.write_transaction(|rows| names.iter().try_for_each(|name| insert_name_segments(rows, name)))
        })?;
        Ok(true)
    }
}
