//! `database_path`: where a project's index file is (the fork's `getDatabasePath` in `src/db/index.ts`).

use std::path::{Path, PathBuf};

use super::code_graph_dir_name_for::code_graph_dir_name_for;
use super::database_filename::DATABASE_FILENAME;
use crate::store::wsl::is_wsl_windows_drive;

/// The index file of the project at `project_root`: `<root>/<data dir>/codegraph.db`. The data directory is
/// `.codegraph`, or the folder `CODEGRAPH_DIR` names (read on every call), or `.codegraph-wsl` for a fresh project
/// on a Windows drive under WSL. A `CODEGRAPH_DIR` that is not valid UTF-8 counts as unset.
pub fn database_path(project_root: &Path) -> PathBuf {
    let configured = std::env::var("CODEGRAPH_DIR").ok();
    let dir = code_graph_dir_name_for(project_root, configured.as_deref(), || {
        is_wsl_windows_drive(project_root)
    });
    project_root.join(dir).join(DATABASE_FILENAME)
}
