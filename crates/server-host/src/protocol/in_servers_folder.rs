//! `in_servers_folder`: whether a request's data folder at a root is the server's own there.

use ::store::location::{code_graph_dir, code_graph_dir_in};
use std::path::Path;

/// Whether the data folder `folder` names at `root` is the server's own there (`code_graph_dir`): the one the
/// builder holds and syncs.
pub(super) fn in_servers_folder(root: &Path, folder: Option<&str>) -> bool {
    code_graph_dir_in(root, folder) == code_graph_dir(root)
}
