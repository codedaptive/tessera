//! `StoreContext::keep`: a store read's value, its error kept for `take_error`.

use super::StoreContext;
use crate::store::StoreError;

impl StoreContext<'_> {
    /// The read's value; on an error, the empty value, and the error kept unless an earlier one is. Crate-visible so
    /// the store driver's tests can put a store error in a context.
    pub(crate) fn keep<T: Default>(&self, read: Result<T, StoreError>) -> T {
        read.unwrap_or_else(|err| {
            if let Ok(mut slot) = self.error.lock() {
                slot.get_or_insert(err);
            }
            T::default()
        })
    }
}
