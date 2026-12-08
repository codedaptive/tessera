//! `remove_directory`: discard the project's data-directory entry, without following a symlink.

use std::io;
use std::path::Path;

use super::remove_directory_in::remove_directory_in;

/// Remove the data-directory entry `CODEGRAPH_DIR` names (read on every call; a value that is not valid UTF-8
/// counts as unset), never following a symlink: `remove_directory_in` with that value.
pub fn remove_directory(project_root: &Path) -> io::Result<()> {
    remove_directory_in(project_root, std::env::var("CODEGRAPH_DIR").ok().as_deref())
}
