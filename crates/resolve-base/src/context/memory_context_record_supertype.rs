//! `MemoryContext::record_supertype`.

use std::sync::atomic::Ordering;

use super::MemoryContext;

impl MemoryContext {
    /// Records a resolved `extends` or `implements` edge from `from_id` to `target_id`, as the store does once the
    /// batch holding it is persisted, and advances the context's supertype generation by one.
    pub fn record_supertype(&self, from_id: &str, target_id: &str) {
        if let Ok(mut edges) = self.supertype_ids.lock() {
            edges
                .entry(from_id.to_string())
                .or_default()
                .push(target_id.to_string());
        }
        self.supertype_generation.fetch_add(1, Ordering::Relaxed);
    }
}
