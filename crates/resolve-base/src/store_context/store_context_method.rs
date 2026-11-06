//! `StoreContext::method`.

use std::time::Instant;

use super::StoreContext;

impl StoreContext<'_> {
    /// Runs the `ResolutionContext` method `name`'s body, counting the call and its time in the profile.
    pub(super) fn method<T>(&self, name: &'static str, body: impl FnOnce() -> T) -> T {
        let began = Instant::now();
        let value = body();
        self.add_counts(name, true, began);
        value
    }
}
