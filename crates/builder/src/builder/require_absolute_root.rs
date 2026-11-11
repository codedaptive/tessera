//! `require_absolute_root`: a root received over IPC must be absolute (4fdda779 service.ts:121-123).

use std::path::Path;

/// `root` itself when it is an absolute path. A relative one would be read against the builder's working folder,
/// not the caller's, so it is refused: "the root must be an absolute path: <root>".
pub(crate) fn require_absolute_root(root: &str) -> Result<&str, String> {
    if Path::new(root).is_absolute() {
        Ok(root)
    } else {
        Err(format!("the root must be an absolute path: {root}"))
    }
}
