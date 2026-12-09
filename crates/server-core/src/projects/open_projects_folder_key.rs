//! `folder_key`: the data-folder part of an open-project row's key (spec rule 39).

use ::store::location::{code_graph_dir, code_graph_dir_in};
use std::path::Path;

/// The data-folder name a request's `folder` (its raw `CODEGRAPH_DIR`; None when unset) gives at `root`, or None
/// when that is the server's own folder there (`code_graph_dir(root)`, from the process's `CODEGRAPH_DIR`). The
/// request's folder resolves through `code_graph_dir_in`, never the server's own setting: unset or blank is the
/// store's default folder (`.codegraph`, or `.codegraph-wsl` for a fresh project on a Windows drive under WSL), and
/// an invalid name is `.codegraph`. It keys None only when it names the same folder as the server's, so a request
/// and the server naming one folder share one row and one handle.
pub(super) fn folder_key(root: &Path, folder: Option<&str>) -> Option<String> {
    let resolved = code_graph_dir_in(root, folder);
    let name = resolved.file_name()?;
    (Some(name) != code_graph_dir(root).file_name()).then(|| name.to_string_lossy().into_owned())
}
