//! `Store::name_segment_vocab_after`: the next page of the segment vocabulary.

use persistence_kit::{Column, StorageError, StoragePredicate, TypedValue};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SegmentVocabReads;
use crate::database::query::ascending::ascending;
use crate::database::query::text_column::text_column;
use crate::row::sql_row;

impl Store {
    /// At most `limit` `(segment, name)` rows of `name_segment_vocab` whose key sorts after `after` (every row for
    /// `None`), in `(segment, name)` order, which the table's primary key serves. Start at `None` and pass the last
    /// pair of each page to get the next; an empty page is the end. A keyset seek on the key: a page starts at the
    /// key's segment, not at the first row, and never loads the vocabulary whole. The search crate calls it through
    /// `SegmentVocabReads` to read the vocabulary the fork reads in its segment queries (queries.ts
    /// `getSegmentNameCounts` and the reads beside it).
    ///
    /// There is no join to `nodes`: a row whose node is gone is still returned, because the fork counts such stale
    /// rows too and drops them only in the node checks that follow (S-167). A reader may call it. A file without the
    /// table reads as empty, as `Store::is_name_segment_vocab_empty` takes it: the Kit reports SQLite's "no such
    /// table" as `StorageError::BackendError`, and only that message is taken for it; any other error is returned.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view
    /// (`SegmentVocabReads for LayeredStore`).
    pub fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SegmentVocabReads::name_segment_vocab_after(layer, after, limit);
        }
        let predicate = after.map(after_key);
        let found = match self.rows().query_projected(
            "name_segment_vocab",
            &["segment", "name"],
            predicate.as_ref(),
            &ascending("name_segment_vocab", &["segment", "name"]),
            Some(limit),
            None,
        ) {
            Ok(found) => found,
            Err(StorageError::BackendError { underlying }) if underlying.contains("no such table") => {
                return Ok(Vec::new())
            }
            Err(err) => return Err(StoreError::Kit(err)),
        };
        found
            .into_iter()
            .map(|row| {
                let row = sql_row(row).map_err(StoreError::Row)?;
                Ok((text_column(&row, "segment")?.to_string(), text_column(&row, "name")?.to_string()))
            })
            .collect()
    }
}

/// `segment > a OR (segment = a AND name > b)`: the rows whose `(segment, name)` key sorts after `(a, b)`.
fn after_key((segment, name): (&str, &str)) -> StoragePredicate {
    let column = |name: &str| Column::new("name_segment_vocab", name);
    let text = |value: &str| TypedValue::Text(value.to_string());
    StoragePredicate::Or(vec![
        StoragePredicate::Gt(column("segment"), text(segment)),
        StoragePredicate::And(vec![
            StoragePredicate::Eq(column("segment"), text(segment)),
            StoragePredicate::Gt(column("name"), text(name)),
        ]),
    ])
}
