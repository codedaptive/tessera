//! `StoreContext::memo_hit`.

use super::StoreContext;

impl StoreContext<'_> {
    /// Counts a memo hit for the method `name` (`method` counts its call and time).
    pub(super) fn memo_hit(&self, name: &'static str) {
        if let Ok(mut profile) = self.profile.lock() {
            profile.methods.entry(name).or_default().memo_hits += 1;
        }
    }
}
