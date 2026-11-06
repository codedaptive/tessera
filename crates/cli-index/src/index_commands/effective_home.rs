//! Home discovery shared by finite-command admission and machine-server release.

use ::cli_support::ServeEnv;
use std::path::PathBuf;

/// An injected home wins; otherwise the standard OS lookup also works when HOME is unset.
pub(super) fn effective_home(env: &ServeEnv) -> Option<PathBuf> {
    env.home.clone().or_else(std::env::home_dir)
}
