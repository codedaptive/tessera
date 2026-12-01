//! `is_absent`: nothing is at a path (fork 4fdda779 teardown.ts `isAbsent`).

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// The fork's `isAbsent`: lstat says NotFound or NotADirectory. Any other lstat error proves nothing is missing, and
/// a dangling symlink is an entry, so it is not absent.
pub(super) fn is_absent(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|err| matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory))
}
