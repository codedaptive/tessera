//! `side_file`: the name of one of SQLite's side files of a database.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// `database` with `suffix` appended to its file name: `<db>-wal`, `<db>-shm`, `<db>-journal`.
pub(super) fn side_file(database: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(database);
    name.push(suffix);
    PathBuf::from(name)
}
