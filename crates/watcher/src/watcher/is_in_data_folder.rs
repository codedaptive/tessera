//! `is_in_data_folder`: whether a path lies inside a CodeGraph data folder.

use ::source_files::is_index_folder;

/// True when any `/`-separated component of the root-relative path `rel` is a CodeGraph data folder for the index
/// kept in `folder`: extract's `is_index_folder`, so `folder` itself, `.codegraph` and every `.codegraph-*` sibling
/// (server spec rule 39). The fold uses it to keep the data folder out of its path sets.
pub fn is_in_data_folder(rel: &str, folder: &str) -> bool {
    rel.split('/').any(|part| is_index_folder(part, folder))
}
