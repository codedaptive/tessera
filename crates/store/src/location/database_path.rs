//! `database_path`: where a project's index file is (the fork's `getDatabasePath` in `src/db/index.ts`).

use std::path::{Path, PathBuf};

use super::database_path_in::database_path_in;

/// The index file of the project at `project_root`, in the data folder `CODEGRAPH_DIR` names (read on every call;
/// a value that is not valid UTF-8 counts as unset): `database_path_in` with that value.
pub fn database_path(project_root: &Path) -> PathBuf {
    database_path_in(project_root, std::env::var("CODEGRAPH_DIR").ok().as_deref())
}
