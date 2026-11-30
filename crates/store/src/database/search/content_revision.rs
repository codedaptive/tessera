//! `Store::content_revision`: the change stamp that moves only when a commit changed index rows.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::IndexLayer;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;
use crate::database::search::read_counter::read_counter;

impl Store {
    /// A counter that moves on with each committed write transaction whose work changed a node, edge, reference or
    /// search-count row, or a file row in a column other than `size` and `modified_at` (`ChangeCountingRows`
    /// decides). A stat-only refresh of a file, a delete that matched nothing, a rolled-back or failed commit and
    /// `set_metadata` leave it where it was. 0 on a store no such write has committed to. A reader sees each
    /// commit's value from its next call.
    ///
    /// Equal values mean no index row changed in between; the value itself means nothing else (the first change
    /// starts it from the clock, see `bump_counter`). One primary-key read.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the overlay's own counter, after the
    /// pin check (`IndexLayer for LayeredStore`).
    pub fn content_revision(&self) -> Result<u64, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return IndexLayer::content_revision(layer);
        }
        Ok(read_counter(self.rows().as_ref(), CONTENT_REVISION_KEY)?.unwrap_or(0))
    }
}
