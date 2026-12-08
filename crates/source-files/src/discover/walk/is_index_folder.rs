//! `is_index_folder`: a folder holding a CodeGraph index, never walked. Public: sync's watcher
//! skips the same folders, through `is_codegraph_data_dir`.

use super::is_plain_folder_name;

/// The fork's `isCodeGraphDataDir` with the index folder's name given by the caller, so a build for a CLI request's
/// folder skips that folder: `.codegraph` and any `.codegraph-*` sibling (another environment's index, such as WSL's
/// `.codegraph-wsl`) whatever `folder` is, and `folder` itself when it is a plain folder name.
pub fn is_index_folder(name: &str, folder: &str) -> bool {
    name == ".codegraph" || name.starts_with(".codegraph-") || (is_plain_folder_name(folder) && name == folder)
}
