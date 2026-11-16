//! `PinnedOpenerDeps` for `PinnedEngine`.

use super::pinned_engine::PinnedEngine;
use crate::pinned_open::{pinned_roots_from_registry, PinnedOpenerDeps};
use std::io::Write;
use std::path::{Path, PathBuf};

impl PinnedOpenerDeps for PinnedEngine {
    fn is_open(&self, root: &Path) -> bool {
        self.engine.is_pinned_open(root)
    }

    fn open(&self, root: &Path) -> Result<(), String> {
        self.engine.open_pinned(root)
    }

    /// One line on stderr, which is the detached server's `server.log`. A line that cannot be written is dropped:
    /// the opener goes on either way.
    fn log(&self, line: &str) {
        let _ = writeln!(std::io::stderr(), "{line}");
    }

    fn list_pinned(&self) -> Result<Vec<PathBuf>, String> {
        Ok(pinned_roots_from_registry(&self.state_dir))
    }
}
