//! Why a pinned root must not be opened (fork 4fdda779 pinned-open.ts:160-174).

use std::path::Path;
use store::location::database_path;

/// Why `root` must not be opened, or None. A directory that is gone has nothing to hold (the builder's sweep tears
/// its registration down on its own schedule), nor does a path that exists but is not a directory; a root with no
/// database is never built from here. The database is `database_path(root)`, Tessera's index file under the
/// project's data directory (`tessera.db`, `CODEGRAPH_DIR` honoured), which is what the fork's
/// `<getCodeGraphDir(root)>/codegraph.db` names for the fork; the fork's file name would never match an index
/// Tessera built. Existence only, as the fork's `existsSync`.
pub(super) fn unopenable_reason(root: &Path) -> Option<&'static str> {
    match std::fs::metadata(root) {
        Err(_) => Some("directory is gone"),
        Ok(meta) if !meta.is_dir() => Some("not a directory"),
        Ok(_) if !database_path(root).exists() => Some("no index"),
        Ok(_) => None,
    }
}
