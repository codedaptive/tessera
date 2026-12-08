//! `is_outside_folder`: whether a path argument lies outside a partial folder.

use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs};
use ::shared::git::default_vcs;

use super::is_partial_folder;

/// Whether `path`, a tool's path argument, lies outside the partial folder at `root`: it is not on disk under
/// `root`, the folder is partial, `root` holds a repository entry of its own (`Vcs::own_repository` is `Embedded` or
/// `OtherWorkingCopy`), and the index listing (`Vcs::tracked_entries`, paths from the working copy's top, which is
/// `root`) holds the path itself or a path under it as a folder, so a typo or a path that exists nowhere is not called
/// outside. A folder with no repository entry of its own (jj-only, or nested in another repository) calls nothing
/// outside: git would walk up and list the enclosing repository, whose paths are not `root`'s. The path is read the
/// way users write it: `\` as `/`, an absolute path under `root` (as given or canonicalized) made relative, then
/// leading `./` and `/` dropped. An empty path is never outside. The checks run cheapest first: a path present in the
/// folder costs one stat; a miss in a partial git folder costs two uncached whole-index listings, one in
/// `is_partial_folder` and one for the tracked paths.
pub fn is_outside_folder(root: &Path, path: &str) -> bool {
    let forward = path.replace('\\', "/");
    let relative = relative_to(root, &forward);
    !relative.is_empty()
        && !root.join(relative).exists()
        && is_partial_folder(root)
        && tracked_at(root, Path::new(relative))
}

/// Whether `root`'s own repository tracks `relative`, as a file or as a folder holding tracked paths. `starts_with`
/// compares whole components, so `outsider/x` does not match `outside`.
fn tracked_at(root: &Path, relative: &Path) -> bool {
    let vcs = default_vcs();
    matches!(
        vcs.own_repository(root),
        Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)
    ) && vcs
        .tracked_entries(root)
        .is_ok_and(|entries| entries.iter().any(|entry| entry.path.starts_with(relative)))
}

fn relative_to<'a>(root: &Path, path: &'a str) -> &'a str {
    let as_path = Path::new(path);
    let mut rest = as_path
        .strip_prefix(root)
        .ok()
        .or_else(|| as_path.strip_prefix(root.canonicalize().ok()?).ok())
        .and_then(Path::to_str)
        .unwrap_or(path);
    while let Some(next) = rest.strip_prefix("./").or_else(|| rest.strip_prefix('/')) {
        rest = next;
    }
    rest
}
