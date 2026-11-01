//! `remove_directory`: discard the project's data-directory entry, without following a symlink.

use std::io;
use std::path::Path;

use super::code_graph_dir::code_graph_dir;

/// Remove the data directory recursively, or unlink a file or symlink in its place.
/// A missing entry is already removed. A symlink's target is never recursively deleted.
pub fn remove_directory(project_root: &Path) -> io::Result<()> {
    let path = code_graph_dir(project_root);
    let metadata = match std::fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileTypeExt;
        // Windows removes directory symlinks with RemoveDirectory, including dangling ones.
        if metadata.file_type().is_symlink_dir() {
            return std::fs::remove_dir(path);
        }
    }
    if metadata.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}
