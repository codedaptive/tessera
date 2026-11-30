//! `LayeredStore::prune_name_segment_vocab`: drop the overlay's vocabulary rows no merged node carries.

use std::collections::HashSet;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::segment_vocab::delete_uncarried_vocab_names::delete_uncarried_vocab_names;

impl LayeredStore {
    /// `Store::prune_name_segment_vocab` over the stack, which the overlay write handle (`LayeredStore::into_store`)
    /// answers with. A read-only layer is `StoreError::ReadOnly` before any read. The names of segmentable nodes in
    /// the merged view are read (`merged_segmentable_name_pages`), then, in one overlay write transaction, every
    /// overlay `name_segment_vocab` row whose name none of them carries is deleted. The merged view is the measure,
    /// not the overlay's own nodes: the overlay's vocabulary holds the base names a heal copied in, and those stay
    /// while a merged node carries them. The base is never written: its vocabulary is the base writer's to prune.
    pub(in crate::database) fn prune_name_segment_vocab(&self) -> Result<(), StoreError> {
        self.overlay.require_writer()?;
        let mut carried: HashSet<String> = HashSet::new();
        self.merged_segmentable_name_pages(|names| {
            carried.extend(names.into_iter().map(str::to_string));
            Ok(())
        })?;
        let carried: HashSet<&str> = carried.iter().map(String::as_str).collect();
        self.overlay.write_transaction(|rows| delete_uncarried_vocab_names(rows, &carried))
    }
}
