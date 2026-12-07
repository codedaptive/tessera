//! `Store::heal_segment_vocab_if_empty`: fill an empty segment vocabulary from the graph's names.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    /// `Store::heal_segment_vocab_if_empty_before` with no before-write step; kept for callers that set no mark first.
    pub fn heal_segment_vocab_if_empty(&self) -> Result<bool, StoreError> {
        self.heal_segment_vocab_if_empty_before(|| Ok(()))
    }
}
