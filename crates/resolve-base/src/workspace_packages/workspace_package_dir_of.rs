//! `workspace_package_dir_of`: the package folder a file is in.

use super::workspace_packages::WorkspacePackages;

/// The folder of the package `file` is in (a workspace member, or a path dependency's target), the outermost when
/// packages nest, or `None`. Every import of a package by its name lands in its folder, inner packages' files included.
pub fn workspace_package_dir_of(ws: &WorkspacePackages, file: &str) -> Option<String> {
    let mut dirs: Vec<&String> = ws.by_name.values().collect();
    dirs.extend(ws.scoped_by_name.values().flat_map(|names| names.values()));
    dirs.retain(|dir| !dir.is_empty());
    dirs.sort_by_key(|dir| dir.len());
    dirs.into_iter()
        .find(|dir| {
            file.strip_prefix(dir.as_str())
                .is_some_and(|r| r.starts_with('/'))
        })
        .cloned()
}
