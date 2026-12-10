//! `indexes_path`: whether Tessera indexes a file, and the words for one it does not.
//! The path-only branch is tested in `indexes_path_tests.rs`; the on-disk branch needs real folders, so it is proven
//! by the ZITs `zit_xiu_imports_ignored_on_disk` (tool-parse-check) and `zit_symbols_in_without_index_record`
//! (tool-symbol).

use ::source_files::{is_source_file, load_scan_config, would_index, IndexAnswer};
use std::path::Path;

/// What the Xiu answers say of a file `indexes_path` rejects (server spec rule 35). The words cover each reason the
/// predicate can reject a file for, so they live beside it and change with it.
pub const NOT_INDEXED: &str =
    "Tessera does not index this file: it is ignored, excluded, or not in a language Tessera parses.";

/// True when Tessera would index the repo-relative `rel` under `root`; a file it would not index answers "not
/// indexed" in plain words rather than stale (server spec rule 35). This is the one not-indexed predicate the Xiu
/// answers consult.
///
/// For a regular file on disk, the answer is discovery's: `would_index` with the project's scan config
/// (`load_scan_config(root)`), so ignore rules, `exclude` patterns and custom extensions all count. That costs one
/// scan of the root per call; the callers ask about a file on disk only when the index holds no record for it, so the
/// scan runs only on that path. For a path with no regular file behind it, `would_index` answers `Missing` or
/// `NotAFile` and cannot say whether the file would be indexed, so the answer is `is_source_file` with no custom
/// extensions and `root` as the project root: by the path, and for a Shopify theme's `templates/` or `sections/` JSON
/// file, by the theme folders under `root`.
pub fn indexes_path(root: &Path, rel: &str) -> bool {
    if !root.join(rel).is_file() {
        return is_source_file(rel, None, Some(root));
    }
    would_index(root, Path::new(rel), &load_scan_config(root)) == IndexAnswer::Indexed
}
