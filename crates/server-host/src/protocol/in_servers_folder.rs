//! `in_servers_folder`: whether a request's data folder at a root is the server's own there.
//!
//! Owed no unit test of its own beyond `same_data_folder_tests`: it reads this process's environment, which the
//! ZITs in session_cli_command_tests.rs and session_cli_tool_call_tests.rs run it with.

use super::same_data_folder::same_data_folder;
use std::path::Path;

/// Whether the data folder `folder` names at `root` is the server's own there (the one this process's
/// `CODEGRAPH_DIR` names): the one the builder holds and syncs.
pub(super) fn in_servers_folder(root: &Path, folder: Option<&str>) -> bool {
    same_data_folder(root, folder, std::env::var("CODEGRAPH_DIR").ok().as_deref())
}
