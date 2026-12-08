//! `is_codegraph_data_dir`: `is_index_folder` with the index folder this process's `CODEGRAPH_DIR` sets. Public for
//! sync's watcher; the walk and the git listing call `is_index_folder` with `ScanConfig`'s folder instead.

use super::is_index_folder;
use crate::discover::env_index_folder;

/// The fork's `isCodeGraphDataDir`: `.codegraph`, any `.codegraph-*` sibling, or the name `CODEGRAPH_DIR` sets when
/// it is a plain folder name.
pub fn is_codegraph_data_dir(name: &str) -> bool {
    is_index_folder(name, &env_index_folder())
}
