//! Root-based rebuild coordination with the public API's legacy identity source.

use super::{read_index_identity, with_rebuild_locks_at_database};
use crate::control::ReleaseOutcome;
use ::store::location::database_path;
use std::path::Path;

/// Selects the owner's database location once, keeping the root-based legacy identity source.
/// Shared coordination holds the exact acquired lock paths through work and best-effort cleanup,
/// including errors and unwinding. A failed release confirmation prevents the writer and work.
pub fn with_rebuild_locks<T>(
    root: &Path,
    release: impl FnOnce(&Path) -> ReleaseOutcome,
    rebuild: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    with_rebuild_locks_at_database(
        root,
        &database_path(&std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf())),
        None,
        || read_index_identity(root),
        release,
        rebuild,
    )
}
