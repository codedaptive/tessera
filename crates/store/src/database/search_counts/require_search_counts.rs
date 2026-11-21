//! `Store::require_search_counts`: refuse a count read while the BM25 counts are not built.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::search_counts_pending::search_counts_pending;

impl Store {
    /// `StoreError::Unreadable` while the counts are pending (`search_counts_pending`): a new index, or one migrated
    /// to version 3, whose `Store::fill_search_counts` has not committed, so the count tables are empty or partial.
    /// One primary-key read of `project_metadata`.
    pub(in crate::database) fn require_search_counts(&self) -> Result<(), StoreError> {
        if !search_counts_pending(self.rows().as_ref())? {
            return Ok(());
        }
        Err(StoreError::Unreadable {
            path: self.path.clone(),
            reason: "the BM25 search counts are not built yet: Store::fill_search_counts builds them".into(),
        })
    }
}
