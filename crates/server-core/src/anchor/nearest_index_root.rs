//! The initialized index shared by server selection and CLI upward path resolution.

use super::nearest_index_root_in::nearest_index_root_in;
use std::path::{Path, PathBuf};

/// `nearest_index_root_in` for the data folder the server's own `CODEGRAPH_DIR` names (read on every call; a
/// value that is not valid UTF-8 counts as unset), as the store's `is_initialized` reads it.
pub fn nearest_index_root(path: &Path) -> Option<PathBuf> {
    nearest_index_root_in(path, std::env::var("CODEGRAPH_DIR").ok().as_deref())
}
