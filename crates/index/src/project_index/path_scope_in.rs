//! `path_scope_in`: the scope reading of named paths for the index kept in a folder. Lead allowance: no sibling
//! test, since `build_scope_ignore` runs git; the sync integration tests prove it.

use std::path::Path;

use crate::ScopeVerdict;
use ::source_files::build_scope_ignore;
use ::watcher::project_index::{project_scan_config, project_scan_config_in};

/// One verdict per root-relative path of `paths`, in order, by `ScopeVerdict::of`, the test `sync_paths` applies to
/// a named path: the project's scan config loaded from `root` (with `index_folder` set to `folder` when one is named,
/// `project_scan_config_in`; else the default folder) and one scope matcher built from it. An empty `paths` answers
/// at once, building neither.
pub fn path_scope_in(root: &Path, paths: &[String], folder: Option<&str>) -> Vec<ScopeVerdict> {
    if paths.is_empty() {
        return Vec::new();
    }
    let scan = match folder {
        Some(name) => project_scan_config_in(root, name),
        None => project_scan_config(root, None),
    };
    let scope = build_scope_ignore(root, &scan, None);
    paths.iter().map(|path| ScopeVerdict::of(path, root, Some(&scan.overrides), &scope)).collect()
}
