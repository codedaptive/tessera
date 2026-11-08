//! POSIX home lookup without changing the process environment.

use std::path::PathBuf;

/// Fork src/utils.ts:311 uses os.homedir(): nonempty HOME, then the account's home.
#[allow(deprecated)] // std's POSIX home_dir performs the account lookup when HOME is absent or empty.
pub(super) fn real_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .or_else(std::env::home_dir)
}
