//! `code_graph_dir_name_for`: the data directory name for one project (the fork's `codeGraphDirNameFor`).

use std::path::Path;

use super::code_graph_dir_name::code_graph_dir_name;
use super::data_dir_names::{DEFAULT_CODEGRAPH_DIR, WSL_CODEGRAPH_DIR};
use super::database_filename::DATABASE_FILENAME;

/// The data directory name for the project at `project_root`. It is `code_graph_dir_name(configured)` unless
/// `CODEGRAPH_DIR` is unset or blank and the project is on a Windows drive under WSL, where Windows-native
/// CodeGraph opens `.codegraph` in the same tree and the two must not share it (issue #995). There:
///
/// 1. `.codegraph-wsl/` exists: it. Once WSL has its own index it keeps it, even after Windows builds a
///    `.codegraph` beside it.
/// 2. `.codegraph/codegraph.db` exists: `.codegraph`. An index built before this default is kept rather than
///    silently rebuilt somewhere else.
/// 3. Neither: `.codegraph-wsl`, so a fresh WSL index never shares.
///
/// `on_wsl_windows_drive` is asked only when `CODEGRAPH_DIR` is unset, as the fork asks it.
pub(super) fn code_graph_dir_name_for(
    project_root: &Path,
    configured: Option<&str>,
    on_wsl_windows_drive: impl FnOnce() -> bool,
) -> String {
    let set = configured.is_some_and(|raw| !raw.trim().is_empty());
    if set || !on_wsl_windows_drive() {
        return code_graph_dir_name(configured);
    }
    if project_root.join(WSL_CODEGRAPH_DIR).is_dir() {
        return WSL_CODEGRAPH_DIR.to_string();
    }
    if project_root
        .join(DEFAULT_CODEGRAPH_DIR)
        .join(DATABASE_FILENAME)
        .exists()
    {
        return DEFAULT_CODEGRAPH_DIR.to_string();
    }
    WSL_CODEGRAPH_DIR.to_string()
}
