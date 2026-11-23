//! `service_home`: the home directory the builder service judges roots against.

use std::path::PathBuf;

/// The fork's `os.homedir()` over `env`: `HOME` when set and not empty, else the account's home. An empty `HOME`
/// counts as unset, as shared's `real_home` reads it; Node's `os.homedir()` answers an empty path for it.
#[allow(deprecated)] // std's POSIX home_dir performs the account lookup when HOME is absent or empty.
pub(super) fn service_home(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    env("HOME").filter(|home| !home.is_empty()).map(PathBuf::from).or_else(std::env::home_dir)
}
