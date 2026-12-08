//! `database_path_in`: where a project's index file is for a given data-folder name (the fork's `getDatabasePath`
//! in `src/db/index.ts`, with the folder passed in rather than read from the environment).

use std::path::{Path, PathBuf};

use super::code_graph_dir_name_for::code_graph_dir_name_for;
use super::database_filename::DATABASE_FILENAME;
use crate::wsl::is_wsl_windows_drive;

/// The index file of the project at `project_root`: `<root>/<data dir>/tessera.db`. `folder` is the data-folder
/// name as `CODEGRAPH_DIR` would carry it. None or blank gives `.codegraph`, or `.codegraph-wsl` for a fresh
/// project on a Windows drive under WSL; an invalid name falls back to `.codegraph` with the one warning.
pub fn database_path_in(project_root: &Path, folder: Option<&str>) -> PathBuf {
    project_root
        .join(code_graph_dir_name_for(project_root, folder, || {
            is_wsl_windows_drive(project_root)
        }))
        .join(DATABASE_FILENAME)
}
