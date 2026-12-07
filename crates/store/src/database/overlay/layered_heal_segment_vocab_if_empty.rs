//! `LayeredStore::heal_segment_vocab_if_empty`: fill an empty merged segment vocabulary into the overlay.

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::{CountReads, SegmentVocabReads};
use crate::database::segment_vocab::any_name_has_segment::any_name_has_segment;
use crate::database::segment_vocab::insert_name_segments::insert_name_segments;

impl LayeredStore {
    /// `Store::heal_segment_vocab_if_empty_before` over the stack, which the overlay write handle
    /// (`LayeredStore::into_store`) answers with. `Ok(true)` when the merged vocabulary (the union of the layers') has
    /// a row; an error from that first read answers `Ok(true)` too, as the plain heal treats its own. `Ok(false)` when
    /// the merged view holds no nodes, so there is nothing to fill it from. Otherwise the segments of every distinct
    /// name of a segmentable kind in the merged view are written into the overlay's vocabulary, one overlay write
    /// transaction per page of the merged catalog (`merged_segmentable_name_pages`) where a name gives a segment, and
    /// the answer is `Ok(true)`. A page where no name gives a segment opens no write transaction, so the heal moves the
    /// overlay's revision only when it writes a vocabulary row. A heal that would write on a read-only layer is
    /// `StoreError::ReadOnly`, before any write: the plain heal's reader branch would open a writer at the overlay's
    /// path, and a sync on the handle must never do that. The base is never written: its vocabulary is the base
    /// writer's to heal.
    ///
    /// `before_write` is called once, immediately before the write transaction of the first page where a name gives a
    /// segment, so before the first vocabulary row is written; never when no row is written (the merged vocabulary
    /// has a row or its read errs, the merged view has no nodes or no segmentable name that gives a segment, or the
    /// layer is read-only). Its error stops the heal with no vocabulary row written and is returned.
    pub(in crate::database) fn heal_segment_vocab_if_empty(
        &self,
        before_write: impl FnOnce() -> Result<(), StoreError>,
    ) -> Result<bool, StoreError> {
        if SegmentVocabReads::name_segment_vocab_after(self, None, 1).map_or(true, |rows| !rows.is_empty()) {
            return Ok(true);
        }
        if CountReads::counts(self)?.nodes == 0 {
            return Ok(false);
        }
        self.overlay.require_writer()?;
        let mut before_write = Some(before_write);
        self.merged_segmentable_name_pages(|names| {
            if !any_name_has_segment(names.iter().copied()) {
                return Ok(());
            }
            if let Some(f) = before_write.take() {
                f()?;
            }
            self.overlay.write_transaction(|rows| names.iter().try_for_each(|name| insert_name_segments(rows, name)))
        })?;
        Ok(true)
    }
}
