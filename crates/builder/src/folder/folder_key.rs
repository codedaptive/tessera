//! `folder_key`: the folder part of a hold's key, shared by the builder and its client (SPEC rule 39).

use std::path::Path;

use store::location::code_graph_dir_in;

use super::{index_folder, named_folder};

/// The data-folder name `folder` gives at `root`, or None when it is the default folder's: `folder` absent or blank,
/// or resolving (store's `code_graph_dir_in`, which maps an invalid name to the default) to the same directory name
/// as the default folder (`index_folder(None)`). So a request naming the default folder's own name and one naming
/// no folder key one hold of one index, never two handles on one database.
pub fn folder_key(root: &Path, folder: Option<&str>) -> Option<String> {
    let name = named_folder(folder)?;
    let resolved = code_graph_dir_in(root, Some(name));
    let default = code_graph_dir_in(root, index_folder(None).as_deref());
    let resolved = resolved.file_name()?;
    (Some(resolved) != default.file_name()).then(|| resolved.to_string_lossy().into_owned())
}
