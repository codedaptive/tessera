//! `create_directory`: prepare the project's data directory without claiming an existing index.

use std::io;
use std::path::Path;

use super::create_directory_in::create_directory_in;

/// Create the data directory `CODEGRAPH_DIR` names (read on every call; a value that is not valid UTF-8 counts as
/// unset), refusing an initialized index with `AlreadyExists`: `create_directory_in` with that value.
pub fn create_directory(project_root: &Path) -> io::Result<()> {
    create_directory_in(project_root, std::env::var("CODEGRAPH_DIR").ok().as_deref())
}
