//! The one spelling of an existing directory the server records and compares: its realpath.

use super::resolve_path;
#[cfg(windows)]
use crate::sensitive_path::strip_win32_namespace_prefix;
use std::path::{Path, PathBuf};

/// The realpath of `p` (made absolute against the process's current directory); the absolute, lexically
/// normalised path itself when it cannot be resolved (it does not exist). On Windows the realpath is in
/// its plain spelling (`C:\x`, never `\\?\C:\x`). The strip is here because Rust's `fs::canonicalize` returns the
/// verbatim `\\?\` form on Windows, which the fork's realpath (`fs.realpathSync.native`, src/utils.ts:277-283) does
/// not give; canonicalizing first also spells 8.3 short names long. The strip works on the path's UTF-16 units, so a
/// name that is not valid Unicode is kept exactly.
pub fn canonical_path(p: &Path) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let absolute = resolve_path(&cwd, p);
    match std::fs::canonicalize(&absolute) {
        #[cfg(windows)]
        Ok(real) => strip_win32_namespace_prefix(&real),
        #[cfg(not(windows))]
        Ok(real) => real,
        Err(_) => absolute,
    }
}
