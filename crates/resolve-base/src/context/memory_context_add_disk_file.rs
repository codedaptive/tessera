//! `MemoryContext::add_disk_file`.

use super::MemoryContext;

impl MemoryContext {
    /// Adds a file that is on disk but not indexed (`node_modules/...`, build output).
    pub fn add_disk_file(&mut self, path: &str, content: &str) {
        self.disk.insert(path.to_string(), content.to_string());
    }
}
