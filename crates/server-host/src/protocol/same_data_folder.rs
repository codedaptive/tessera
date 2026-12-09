//! `same_data_folder`: whether two data-folder names resolve to one folder at a root.

use ::store::location::code_graph_dir_in;
use std::path::Path;

/// Whether `folder` and `server` resolve to the same data folder at `root` (`code_graph_dir_in`).
pub(super) fn same_data_folder(root: &Path, folder: Option<&str>, server: Option<&str>) -> bool {
    code_graph_dir_in(root, folder) == code_graph_dir_in(root, server)
}
