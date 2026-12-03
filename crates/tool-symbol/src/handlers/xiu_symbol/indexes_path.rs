//! `indexes_path`: whether Tessera indexes a file, and the words for one it does not.

use ::source_files::is_source_file;
use std::path::Path;

/// What A1 and A2 say of a file `indexes_path` rejects (server spec rule 35). The words state the predicate's
/// reason, so they live beside it and change with it.
pub(super) const NOT_INDEXED: &str =
    "Tessera does not index this file: it is not in a language Tessera parses.";

/// True when Tessera would index the repo-relative `rel` under `root`; a file it would not index answers "not
/// indexed" in plain words rather than stale (server spec rule 35). Decided by discovery's `is_source_file` with no
/// custom extensions and `root` as the project root: by the path, and for a Shopify theme's `templates/` or
/// `sections/` JSON file, by the theme folders under `root`. It does not read ignore rules. This is the one
/// not-indexed predicate (A1 and A2 consult it).
pub fn indexes_path(root: &Path, rel: &str) -> bool {
    is_source_file(rel, None, Some(root))
}
