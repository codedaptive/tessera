//! `StoreContext::profile`.

use super::{ContextProfile, StoreContext};

impl StoreContext<'_> {
    /// The counts of every method call and every store and disk read the context made so far.
    pub fn profile(&self) -> ContextProfile {
        self.profile.lock().map(|p| p.clone()).unwrap_or_default()
    }
}
