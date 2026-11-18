//! `find_short_name_owner`: another program that already answers to the short name on PATH.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The first executable file named `name` in the `path` list (`$PATH`'s form) that is not one of `ours`, compared
/// after resolving links, so a link to our binary is ours. As the shell searches PATH, an empty entry is `cwd` and a
/// relative entry resolves against `cwd`. None when every hit is ours.
pub fn find_short_name_owner(path: &str, name: &str, ours: &[PathBuf], cwd: &Path) -> Option<PathBuf> {
    let ours: Vec<PathBuf> = ours.iter().map(|p| resolved(p)).collect();
    path.split(':')
        .map(|dir| cwd.join(dir).join(name))
        .filter(|candidate| is_executable_file(candidate))
        .find(|candidate| !ours.contains(&resolved(candidate)))
}

fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn is_executable_file(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}
