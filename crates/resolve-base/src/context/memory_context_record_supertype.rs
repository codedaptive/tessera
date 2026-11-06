//! `MemoryContext::record_supertype`.

use super::MemoryContext;

impl MemoryContext {
    /// Records a resolved `extends` or `implements` edge from `from_id` to `target_id`, as the store does once the
    /// batch holding it is persisted.
    pub fn record_supertype(&self, from_id: &str, target_id: &str) {
        if let Ok(mut edges) = self.supertype_ids.lock() {
            edges
                .entry(from_id.to_string())
                .or_default()
                .push(target_id.to_string());
        }
    }
}
