//! `index_folder_from`: the index folder's name a `CODEGRAPH_DIR` value sets.

use crate::discover::walk::is_plain_folder_name;

/// The server spec's rule 39 index folder: `value` when it is a plain folder name, else `.codegraph` (unset, or not a
/// plain name). A non-UTF-8 value is read lossily first.
pub(in crate::discover) fn index_folder_from(value: Option<&std::ffi::OsStr>) -> String {
    value
        .map(|folder| folder.to_string_lossy().into_owned())
        .filter(|folder| is_plain_folder_name(folder))
        .unwrap_or_else(|| ".codegraph".to_string())
}
