// The paths the build script watches for HEAD moving; shared with the crate's tests through `#[path]`.

use std::path::{Path, PathBuf};

/// The paths whose change means HEAD moved, in order: this worktree's `own_store/HEAD`, the `shared_store`'s
/// `packed-refs`, and, with both `shared_store` and `branch` (a full ref), what `watched_ref` picks for the branch:
/// its loose ref, or while it has none (it is only in packed-refs) the nearest existing directory above it under
/// `refs`, since cargo scans a watched directory whole and so sees the ref created. Only the paths `exists` accepts:
/// cargo reruns the script on every build for a path that does not exist.
pub(crate) fn watch_paths(
    own_store: Option<&Path>,
    shared_store: Option<&Path>,
    branch: Option<&str>,
    exists: &dyn Fn(&Path) -> bool,
) -> Vec<PathBuf> {
    let head = own_store.map(|own| own.join("HEAD"));
    let packed = shared_store.map(|shared| shared.join("packed-refs"));
    let branch_ref = shared_store
        .zip(branch)
        .and_then(|(shared, branch)| super::watched_ref::watched_ref(shared, branch, exists));
    [head, packed, branch_ref]
        .into_iter()
        .flatten()
        .filter(|path| exists(path))
        .collect()
}
