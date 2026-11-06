//! `same_directory`: whether two paths name one folder, however each is spelled.

use std::path::Path;

/// The fork's `sameDirectory`. git answers with the on-disk spelling (links followed) while callers hand in theirs,
/// so the two are compared by their canonical form, lowercased on Windows where NTFS ignores case. For comparing
/// only: the paths this module returns keep their own spelling.
pub(super) fn same_directory(a: &Path, b: &Path) -> bool {
    a == b || identity(a) == identity(b)
}

fn identity(p: &Path) -> String {
    let real = crate::shared::git::canonical_path(p).to_string_lossy().into_owned();
    if cfg!(windows) {
        real.to_lowercase()
    } else {
        real
    }
}
