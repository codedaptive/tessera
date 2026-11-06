//! `workspace_targets_of`: where an import of a project package lands.

use super::declared_entries::declared_entries;
use super::directory_with_subpath::directory_with_subpath;
use super::match_package::match_package;
use super::workspace_import_targets::WorkspaceImportTargets;
use super::workspace_packages::WorkspacePackages;

/// What the package's manifest declares for the import (a bare ohpm member's entry file, else its `exports` entry and
/// `main`-style fields) and the directory form of the import. `None` when no package name matches. (The fork's
/// `workspaceImportTargets`.)
pub fn workspace_targets_of(
    import_path: &str,
    ws: &WorkspacePackages,
    from_file: Option<&str>,
) -> Option<WorkspaceImportTargets> {
    let (name, dir) = match_package(import_path, ws, from_file)?;
    let subpath = &import_path[name.len()..];
    let ohpm = if subpath.is_empty() {
        ws.entry_by_name.get(&name)
    } else {
        None
    };
    let declared = match ohpm {
        Some(entry) => vec![entry.clone()],
        None => declared_entries(ws.entries_by_dir.get(&dir), subpath),
    };
    Some(WorkspaceImportTargets {
        declared,
        directory: directory_with_subpath(&dir, subpath),
        package_dir: dir,
    })
}
