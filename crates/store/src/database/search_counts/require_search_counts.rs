//! `Store::require_search_counts`: refuse a count read while the BM25 counts are not built.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::search_counts_pending_key::SEARCH_COUNTS_PENDING_KEY;

impl Store {
    /// `StoreError::Unreadable` while `SEARCH_COUNTS_PENDING_KEY` is set: the index was migrated to version 3 but
    /// the writer open's count backfill has not committed, so the count tables are empty or partial. One primary-key
    /// read of `project_metadata`.
    pub(in crate::database) fn require_search_counts(&self) -> Result<(), StoreError> {
        match self.metadata(SEARCH_COUNTS_PENDING_KEY)? {
            None => Ok(()),
            Some(_) => Err(StoreError::Unreadable {
                path: self.path.clone(),
                reason: "the BM25 search counts are pending: the writer open's count backfill has not run".into(),
            }),
        }
    }
}
