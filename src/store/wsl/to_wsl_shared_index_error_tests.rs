//! `to_wsl_shared_index_error`: the fork's wsl-shared-index `toWslSharedIndexError` cases.

use std::path::{Path, PathBuf};

use super::to_wsl_shared_index_error::to_wsl_shared_index_error;

const SHARED_DB: &str = "/mnt/c/src/app/.codegraph/codegraph.db";

/// A SQLite I/O error as SQLite reports it (`SQLITE_IOERR_LOCK`).
fn io_error() -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(3850),
        Some("disk I/O error".to_string()),
    )
}

#[test]
fn rewrites_an_io_error_on_the_default_index_of_a_wsl_drive_project() {
    let err = to_wsl_shared_index_error(&io_error(), Path::new(SHARED_DB), Some(true));
    let Some(err) = err else {
        panic!("expected the WSL guidance");
    };
    let message = err.to_string();
    assert!(message.contains("disk I/O error on the CodeGraph index at /mnt/c/src/app/.codegraph\n"));
    assert!(message.contains("Windows and WSL can't share one index on a Windows drive"));
    assert!(message.contains("CODEGRAPH_DIR=.codegraph-wsl"));
    assert!(message.contains("codegraph init"));
    assert_eq!(err.extended_code, Some(3850));
    assert_eq!(err.reason, "disk I/O error");
    assert_eq!(err.data_dir, PathBuf::from("/mnt/c/src/app/.codegraph"));
}

#[test]
fn leaves_the_error_alone_off_wsl() {
    assert!(to_wsl_shared_index_error(&io_error(), Path::new(SHARED_DB), Some(false)).is_none());
}

#[test]
fn leaves_the_error_alone_on_a_native_wsl_path() {
    let native = Path::new("/home/me/app/.codegraph/codegraph.db");
    assert!(to_wsl_shared_index_error(&io_error(), native, Some(true)).is_none());
}

#[test]
fn does_not_treat_mnt_wsl_as_a_windows_drive() {
    let linux_mount = Path::new("/mnt/wsl/app/.codegraph/codegraph.db");
    assert!(to_wsl_shared_index_error(&io_error(), linux_mount, Some(true)).is_none());
}

#[test]
fn leaves_the_error_alone_when_wsl_already_has_its_own_index_directory() {
    let own = Path::new("/mnt/c/src/app/.codegraph-wsl/codegraph.db");
    assert!(to_wsl_shared_index_error(&io_error(), own, Some(true)).is_none());
}

#[test]
fn leaves_other_sqlite_errors_alone() {
    let busy = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(5),
        Some("database is locked".to_string()),
    );
    assert!(to_wsl_shared_index_error(&busy, Path::new(SHARED_DB), Some(true)).is_none());
}

#[test]
fn never_fires_off_linux_with_real_detection() {
    if !cfg!(target_os = "linux") {
        assert!(to_wsl_shared_index_error(&io_error(), Path::new(SHARED_DB), None).is_none());
    }
}
