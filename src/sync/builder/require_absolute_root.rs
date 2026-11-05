//! Validate roots received over IPC (4fdda779 cli-jobs.ts:202-205).

use std::path::Path;

/// A relative root would select this process's working directory, not the caller's.
pub(crate) fn require_absolute_root(root: &str) -> Result<&str, String> {
    if Path::new(root).is_absolute() {
        Ok(root)
    } else {
        Err(format!("the root must be an absolute path: {root}"))
    }
}
