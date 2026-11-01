//! `MemoryContext::record_unresolved_supertype`.

use super::MemoryContext;

impl MemoryContext {
    /// Records an `extends` or `implements` reference of `from_id` that resolved to nothing.
    pub fn record_unresolved_supertype(&self, from_id: &str, name: &str) {
        if let Ok(mut names) = self.unresolved_supertypes.lock() {
            names
                .entry(from_id.to_string())
                .or_default()
                .push(name.to_string());
        }
    }
}
