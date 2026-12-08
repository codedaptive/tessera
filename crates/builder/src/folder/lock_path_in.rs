//! `lock_path_in`: where a root's writer-lock file is for a request's folder.

use std::path::{Path, PathBuf};

use host_lock::writer::writer_pid_path;
use store::location::code_graph_dir_in;

use super::named_folder;

/// `lock_file` (`writer.pid` or `rebuild.pid`) of `root` in `folder`: for a named folder (`named_folder`), in that
/// folder of the canonical root (an unresolved root kept as written, as `writer_pid_path` does); for the default
/// folder, host_lock's `writer_pid_path`.
pub(crate) fn lock_path_in(root: &Path, folder: Option<&str>, lock_file: &str) -> PathBuf {
    let Some(name) = named_folder(folder) else {
        return writer_pid_path(root, lock_file);
    };
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    code_graph_dir_in(&root, Some(name)).join(lock_file)
}
