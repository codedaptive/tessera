//! `PinnedOpener::waiting`, for tests that must know a second `pass` is waiting before they release the first.

use super::PinnedOpener;
use std::sync::PoisonError;

impl PinnedOpener {
    /// How many `pass` calls are waiting for the pass in flight.
    pub(super) fn waiting(&self) -> usize {
        self.flight.lock().unwrap_or_else(PoisonError::into_inner).waiting
    }
}
