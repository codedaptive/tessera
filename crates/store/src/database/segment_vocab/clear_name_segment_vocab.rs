//! `Store::clear_name_segment_vocab`: empty the segment vocabulary.

use persistence_kit::StoragePredicate;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// Delete every `name_segment_vocab` row in one write transaction (the fork's `clearNameSegmentVocab`,
    /// queries.ts:1101): a full index of a fresh database is to call it at its start, and node writes of a segmentable
    /// kind fill the table again. A reader is refused (`StoreError::ReadOnly`). The vocabulary is not index content,
    /// so the content revision stays where it was.
    /// On an overlay write handle (`LayeredStore::into_store`) it empties the overlay's own vocabulary only; the base's
    /// rows stay, so the merged vocabulary (the union) still holds them.
    pub fn clear_name_segment_vocab(&self) -> Result<(), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.overlay.clear_name_segment_vocab();
        }
        self.write_transaction(|rows| {
            rows.delete("name_segment_vocab", &StoragePredicate::IsTrue)
                .map_err(StoreError::Kit)?;
            Ok(())
        })
    }
}
