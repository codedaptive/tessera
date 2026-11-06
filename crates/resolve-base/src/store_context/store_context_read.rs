//! `StoreContext::read`.

use std::time::Instant;

use super::StoreContext;

impl StoreContext<'_> {
    /// Runs the store or disk read `name`, counting the call and its time in the profile.
    pub(super) fn read<T>(&self, name: &'static str, read: impl FnOnce() -> T) -> T {
        let began = Instant::now();
        let value = read();
        self.add_counts(name, false, began);
        value
    }
}
