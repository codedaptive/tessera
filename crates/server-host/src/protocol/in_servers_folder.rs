//! `in_servers_folder`: whether a request's data folder at a root is the server's own there.

use super::same_data_folder::same_data_folder;
use ::server_core::anchor::server_data_folder;
use std::path::Path;

/// Whether the data folder `folder` names at `root` is the server's own there (the one this process's
/// `CODEGRAPH_DIR` names, `server_data_folder`): the one the builder holds and syncs.
pub(super) fn in_servers_folder(root: &Path, folder: Option<&str>) -> bool {
    same_data_folder(root, folder, server_data_folder().as_deref())
}
