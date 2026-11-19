//! `MemoryContext::record_supertype`.

use std::sync::atomic::Ordering;

use super::{next_supertype_generation, MemoryContext};

impl MemoryContext {
    /// Records a resolved `extends` or `implements` edge from `from_id` to `target_id`, as the store does once the
    /// batch holding it is persisted, and moves the context to a new supertype generation.
    pub fn record_supertype(&self, from_id: &str, target_id: &str) {
        if let Ok(mut edges) = self.supertype_ids.lock() {
            edges
                .entry(from_id.to_string())
                .or_default()
                .push(target_id.to_string());
        }
        self.supertype_generation
            .store(next_supertype_generation(), Ordering::Relaxed);
    }
}
