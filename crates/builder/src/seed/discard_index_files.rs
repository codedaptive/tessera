//! `discard_index_files`: drop a root's index for a caller that already holds the root.
//! Proved by discard_index_files_keeps_the_locks_and_gitignore in discard_index_files_tests.rs.

use std::io::Error;
use std::path::Path;

use store::location::database_path_in;

use super::clear_data_folder::clear_data_folder;
use crate::folder::index_folder;

/// Drop `root`'s index in `folder` (None is the default folder, `index_folder`): remove everything in its data
/// folder but `.gitignore`, `writer.pid` and `rebuild.pid`, which are the caller's own and stay as they are. With no
/// index there, nothing is touched. Takes and releases no lock: the caller must hold the root's `writer.pid` in that
/// folder and have closed its store on that index. An `Other` error when an entry could not be removed.
pub(crate) fn discard_index_files(root: &Path, folder: Option<&str>) -> std::io::Result<()> {
    let db = database_path_in(root, index_folder(folder).as_deref());
    if !db.exists() || db.parent().is_some_and(clear_data_folder) {
        return Ok(());
    }
    Err(Error::other(format!("could not remove the index of {}", root.display())))
}
