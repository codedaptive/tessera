//! `Store::prune_name_segment_vocab`: drop the vocabulary rows of names no symbol carries any more.

use std::collections::{BTreeSet, HashSet};

use persistence_kit::StoragePredicate;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::segment_vocab::segmentable_kind_filter::segmentable_kind_filter;

impl Store {
    /// In one write transaction, delete every `name_segment_vocab` row whose name no node of a segmentable kind
    /// carries (the fork's `pruneNameSegmentVocab`, queries.ts:1115, `name NOT IN (SELECT name FROM nodes WHERE
    /// kind NOT IN ('file', 'import'))`): a name deleted or renamed since it was written, or one only an import
    /// carries. A full index over an existing graph is to call it once everything is stored. The Kit has no subquery,
    /// so the vocabulary's names and the segmentable node names are read and compared here, and the missing names
    /// deleted with chunked `IN` lists (`text_in_chunks`); the rows left are those the fork's statement leaves. A
    /// reader is refused (`StoreError::ReadOnly`).
    pub fn prune_name_segment_vocab(&self) -> Result<(), StoreError> {
        self.write_transaction(|rows| {
            let nodes = projected(rows, "nodes", &["name"], &segmentable_kind_filter())?;
            let carried = nodes
                .iter()
                .map(|row| text_column(row, "name"))
                .collect::<Result<HashSet<_>, _>>()?;
            let vocab = projected(rows, "name_segment_vocab", &["name"], &StoragePredicate::IsTrue)?;
            let names = vocab
                .iter()
                .map(|row| text_column(row, "name"))
                .collect::<Result<BTreeSet<_>, _>>()?;
            let missing: Vec<&str> = names.into_iter().filter(|name| !carried.contains(name)).collect();
            for predicate in text_in_chunks("name_segment_vocab", "name", &missing) {
                rows.delete("name_segment_vocab", &predicate)
                    .map_err(StoreError::Kit)?;
            }
            Ok(())
        })
    }
}
