//! `StoreContext::take_error`.

use super::StoreContext;
use crate::store::StoreError;

impl StoreContext<'_> {
    /// The first store error a read met since the last call, if any; the reads that met it answered empty.
    pub fn take_error(&self) -> Option<StoreError> {
        self.error.lock().ok().and_then(|mut slot| slot.take())
    }
}
