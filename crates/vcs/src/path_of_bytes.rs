//! `path_of_bytes`: the path a raw byte name from git stands for.

use std::path::PathBuf;

/// The path git printed as `bytes`: those very bytes, since a unix file name is any bytes but NUL and `/`.
#[cfg(unix)]
pub(crate) fn path_of_bytes(bytes: &[u8]) -> PathBuf {
    PathBuf::from(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(bytes))
}

/// The path git printed as `bytes`, decoded as lossy UTF-8: off unix a path is not raw bytes.
#[cfg(not(unix))]
pub(crate) fn path_of_bytes(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}
