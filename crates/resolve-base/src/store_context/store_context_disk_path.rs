//! `StoreContext::disk_path`.

use std::path::PathBuf;

use super::StoreContext;

impl StoreContext<'_> {
    /// Where the project-relative `path` is on disk (`""` is the root).
    pub(super) fn disk_path(&self, path: &str) -> PathBuf {
        if path.is_empty() {
            self.root.clone()
        } else {
            self.root.join(path)
        }
    }
}
