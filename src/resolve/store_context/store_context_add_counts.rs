//! `StoreContext::add_counts`: one counted call in the profile.

use std::time::Instant;

use super::{ReadCounts, StoreContext};

impl StoreContext<'_> {
    /// Counts one call of `name`, begun at `began`, in the profile's method table (`is_method`) or read table.
    pub(super) fn add_counts(&self, name: &'static str, is_method: bool, began: Instant) {
        let nanos = began.elapsed().as_nanos();
        if let Ok(mut profile) = self.profile.lock() {
            let table = if is_method {
                &mut profile.methods
            } else {
                &mut profile.reads
            };
            let counts: &mut ReadCounts = table.entry(name).or_default();
            counts.calls += 1;
            counts.nanos += nanos;
        }
    }
}
