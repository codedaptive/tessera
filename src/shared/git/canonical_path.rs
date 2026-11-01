//! The one spelling of an existing directory the server records and compares: its realpath.

use super::resolve_path;
use std::path::{Path, PathBuf};

/// The realpath of `p` (made absolute against the process's current directory); the absolute, lexically
/// normalised path itself when it cannot be resolved (it does not exist).
pub fn canonical_path(p: &Path) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let absolute = resolve_path(&cwd, p);
    std::fs::canonicalize(&absolute).unwrap_or(absolute)
}
