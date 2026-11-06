//! `MemoryContext::add_file`.

use super::MemoryContext;

impl MemoryContext {
    /// Adds a file that is both indexed and on disk.
    pub fn add_file(&mut self, path: &str, content: &str) {
        self.indexed.insert(path.to_string());
        self.disk.insert(path.to_string(), content.to_string());
    }
}
