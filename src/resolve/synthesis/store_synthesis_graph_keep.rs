//! Keep read errors while answering the synthesis trait's empty values (fork 4fdda779).

use super::StoreSynthesisGraph;
use crate::store::StoreError;

impl StoreSynthesisGraph<'_> {
    pub(super) fn keep<T: Default>(&self, read: Result<T, StoreError>) -> T {
        read.unwrap_or_else(|err| {
            if let Ok(mut slot) = self.error.lock() {
                slot.get_or_insert(err);
            }
            T::default()
        })
    }
}
