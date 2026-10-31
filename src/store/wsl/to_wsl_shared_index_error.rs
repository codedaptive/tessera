//! `to_wsl_shared_index_error`: the WSL guidance in place of an I/O error, when it applies (the fork's
//! `toWslSharedIndexError`).

use std::path::Path;

use super::is_sqlite_io_error::is_sqlite_io_error;
use super::is_windows_drive_mount::is_windows_drive_mount;
use super::is_wsl_windows_drive::is_wsl_windows_drive;
use super::wsl_shared_index_error::WslSharedIndexError;
use crate::store::location::DEFAULT_CODEGRAPH_DIR;
use crate::store::open_error::sqlite_message;

/// The error to report in place of `err`, raised on the database at `db_path`: a `WslSharedIndexError` when a SQLite
/// I/O error hit the default-named index (`.codegraph`) of a project on a Windows drive under WSL, else `None`
/// (report `err` unchanged).
///
/// Only `.codegraph` counts: it is the directory Windows CodeGraph opens too. A WSL index that already has its own
/// directory (`.codegraph-wsl`, or any `CODEGRAPH_DIR`) hit some other I/O failure, and the advice would mislead.
///
/// `is_wsl` decides WSL for tests: `None` detects it (`is_wsl_windows_drive`), `Some(w)` takes `w` and checks only
/// that the path is under `/mnt/<drive>`.
pub(in crate::store) fn to_wsl_shared_index_error(
    err: &rusqlite::Error,
    db_path: &Path,
    is_wsl: Option<bool>,
) -> Option<WslSharedIndexError> {
    if !is_sqlite_io_error(err) {
        return None;
    }
    let data_dir = db_path.parent()?;
    if data_dir.file_name()? != DEFAULT_CODEGRAPH_DIR {
        return None;
    }
    let on_wsl_windows_drive = match is_wsl {
        None => is_wsl_windows_drive(db_path),
        Some(wsl) => wsl && is_windows_drive_mount(&db_path.to_string_lossy()),
    };
    let extended_code = match err {
        rusqlite::Error::SqliteFailure(failure, _) => Some(failure.extended_code),
        _ => None,
    };
    on_wsl_windows_drive.then(|| WslSharedIndexError {
        reason: sqlite_message(err),
        extended_code,
        data_dir: data_dir.to_path_buf(),
    })
}
