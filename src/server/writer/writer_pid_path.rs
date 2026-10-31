//! Where a project's writer lock lives.

use std::path::{Path, PathBuf};

/// `<root>/.codegraph/<lock_file>`, with `root` by its real path (as written when it cannot be resolved), as
/// the fork's `getWriterPidPath`: every spelling of one project names one lock.
pub fn writer_pid_path(project_root: &Path, lock_file: &str) -> PathBuf {
    let root = std::fs::canonicalize(project_root).unwrap_or_else(|_| project_root.to_path_buf());
    root.join(".codegraph").join(lock_file)
}
