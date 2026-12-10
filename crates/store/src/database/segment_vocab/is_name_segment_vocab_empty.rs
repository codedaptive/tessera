//! `Store::is_name_segment_vocab_empty`: whether the segment vocabulary has no rows.

use persistence_kit::StorageError;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// True when `name_segment_vocab` has no row (the fork's `isNameSegmentVocabEmpty`, queries.ts:1124): an index
    /// whose vocabulary was never filled, which `Store::heal_segment_vocab_if_empty_before` then fills. One row is read
    /// at most, and a reader may ask. A file without the table counts as empty, as in the fork: the Kit reports
    /// SQLite's "no such table" as `StorageError::BackendError`, and only that message is taken for it; any other
    /// error is returned.
    pub fn is_name_segment_vocab_empty(&self) -> Result<bool, StoreError> {
        match self
            .rows()
            .query_projected("name_segment_vocab", &["segment"], None, &[], Some(1), None)
        {
            Ok(found) => Ok(found.is_empty()),
            Err(StorageError::BackendError { underlying }) if underlying.contains("no such table") => Ok(true),
            Err(err) => Err(StoreError::Kit(err)),
        }
    }
}
