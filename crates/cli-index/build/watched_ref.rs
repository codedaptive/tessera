// The path the build script watches for the branch HEAD names; shared with the crate's tests through `#[path]`.

use std::path::{Component, Path, PathBuf};

/// The path to watch for `branch_ref` (a full ref from ccvcslib's `checked_out`) under the shared git dir `common`:
/// the loose ref when it exists, else its nearest existing directory no higher than `common/refs`, so creating the
/// ref changes a watched directory. None when `branch_ref` is not under `refs/`, has a `..` component, or
/// `common/refs` is missing. Nothing outside `common/refs` is returned: cargo scans a watched directory whole.
pub(crate) fn watched_ref(common: &Path, branch_ref: &str, exists: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    let relative = Path::new(branch_ref);
    if !branch_ref.starts_with("refs/") || relative.components().any(|part| part == Component::ParentDir) {
        return None;
    }
    let refs = common.join("refs");
    common
        .join(relative)
        .ancestors()
        .take_while(|path| path.starts_with(&refs))
        .find(|path| exists(path))
        .map(Path::to_path_buf)
}
