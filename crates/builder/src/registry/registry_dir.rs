//! Where the records live (fork 4fdda779 project-registry.ts:90-93).

use std::path::{Path, PathBuf};

/// `<state dir>/projects`: machine-wide, shared by the server and every CLI command of one state dir.
pub fn registry_dir(state_dir: &Path) -> PathBuf {
    state_dir.join("projects")
}
