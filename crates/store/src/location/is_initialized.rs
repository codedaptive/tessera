//! `is_initialized`: distinguish an index schema from an incomplete or foreign database file.

use std::path::Path;

use super::is_initialized_in::is_initialized_in;

/// Whether this project has an index in the data folder `CODEGRAPH_DIR` names (read on every call; a value that
/// is not valid UTF-8 counts as unset): `is_initialized_in` with that value.
pub fn is_initialized(project_root: &Path) -> bool {
    is_initialized_in(project_root, std::env::var("CODEGRAPH_DIR").ok().as_deref())
}
