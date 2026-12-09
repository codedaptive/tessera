//! `in_servers_folder`: whether a request's data folder at a root is the server's own there.

use ::store::location::code_graph_dir_in;
use std::path::Path;

/// Whether the data folder `folder` names at `root` is the server's own there (the one this process's
/// `CODEGRAPH_DIR` names): the one the builder holds and syncs.
pub(super) fn in_servers_folder(root: &Path, folder: Option<&str>) -> bool {
    same_data_folder(root, folder, std::env::var("CODEGRAPH_DIR").ok().as_deref())
}

/// Whether `folder` and `server` resolve to the same data folder at `root` (`code_graph_dir_in`).
pub(super) fn same_data_folder(root: &Path, folder: Option<&str>, server: Option<&str>) -> bool {
    code_graph_dir_in(root, folder) == code_graph_dir_in(root, server)
}
