//! `create_directory`: prepare the project's data directory without claiming an existing index.

use std::io;
use std::path::Path;

use super::code_graph_dir::code_graph_dir;
use super::ensure_gitignore::ensure_gitignore;
use super::is_initialized::is_initialized;

/// Create the directory and best-effort wildcard gitignore. Incomplete databases may be repaired
/// by the caller; an initialized project is refused with `AlreadyExists` before changing anything.
pub fn create_directory(project_root: &Path) -> io::Result<()> {
    if is_initialized(project_root) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!(
                "CodeGraph already initialized in {}",
                project_root.display()
            ),
        ));
    }
    let directory = code_graph_dir(project_root);
    std::fs::create_dir_all(&directory)?;
    let _ = ensure_gitignore(&directory.join(".gitignore"));
    Ok(())
}
