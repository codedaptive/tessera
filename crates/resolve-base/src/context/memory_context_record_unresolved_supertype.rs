//! `MemoryContext::record_unresolved_supertype`.

use std::sync::atomic::Ordering;

use super::{next_supertype_generation, MemoryContext};

impl MemoryContext {
    /// Records an `extends` or `implements` reference of `from_id` that resolved to nothing, and moves the context to
    /// a new supertype generation.
    pub fn record_unresolved_supertype(&self, from_id: &str, name: &str) {
        if let Ok(mut names) = self.unresolved_supertypes.lock() {
            names
                .entry(from_id.to_string())
                .or_default()
                .push(name.to_string());
        }
        self.supertype_generation
            .store(next_supertype_generation(), Ordering::Relaxed);
    }
}
