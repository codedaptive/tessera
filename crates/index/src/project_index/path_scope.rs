//! `path_scope`: the scope reading of named paths. Lead allowance (sync-sync-paths): no sibling test, since
//! `build_scope_ignore` runs git; the sync ZITs prove it.

use std::path::Path;

use crate::ScopeVerdict;
use ::source_files::build_scope_ignore;

/// One verdict per root-relative path of `paths`, in order, by `ScopeVerdict::of`, the test `sync_paths` applies to
/// a named path: the project's scan config loaded from `root` and one scope matcher built from it. An empty `paths`
/// answers at once, building neither.
pub fn path_scope(root: &Path, paths: &[String]) -> Vec<ScopeVerdict> {
    if paths.is_empty() {
        return Vec::new();
    }
    let scan = ::watcher::project_index::project_scan_config(root, None);
    let scope = build_scope_ignore(root, &scan, None);
    paths.iter().map(|path| ScopeVerdict::of(path, root, Some(&scan.overrides), &scope)).collect()
}
