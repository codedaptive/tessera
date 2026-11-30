//! `Store::prune_name_segment_vocab`: drop the vocabulary rows of names no symbol carries any more.

use std::collections::HashSet;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::segment_vocab::delete_uncarried_vocab_names::delete_uncarried_vocab_names;
use crate::database::segment_vocab::segmentable_kind_filter::segmentable_kind_filter;

impl Store {
    /// In one write transaction, delete every `name_segment_vocab` row whose name no node of a segmentable kind
    /// carries (the fork's `pruneNameSegmentVocab`, queries.ts:1115, `name NOT IN (SELECT name FROM nodes WHERE
    /// kind NOT IN ('file', 'import'))`): a name deleted or renamed since it was written, or one only an import
    /// carries. A full index over an existing graph is to call it once everything is stored. The Kit has no subquery,
    /// so the segmentable node names are read here and the rest left to `delete_uncarried_vocab_names`; the rows left
    /// are those the fork's statement leaves. A reader is refused (`StoreError::ReadOnly`).
    /// On an overlay write handle (`LayeredStore::into_store`) it prunes the overlay's own vocabulary against the
    /// names of the merged view and never writes the base (`LayeredStore::prune_name_segment_vocab`).
    pub fn prune_name_segment_vocab(&self) -> Result<(), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.prune_name_segment_vocab();
        }
        self.write_transaction(|rows| {
            let nodes = projected(rows, "nodes", &["name"], &segmentable_kind_filter())?;
            let carried = nodes
                .iter()
                .map(|row| text_column(row, "name"))
                .collect::<Result<HashSet<_>, _>>()?;
            delete_uncarried_vocab_names(rows, &carried)
        })
    }
}
