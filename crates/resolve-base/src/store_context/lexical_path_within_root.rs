//! `lexical_path_within_root`: the fork's `lexicalPathWithinRoot` (src/utils.ts:110-126), with the containment test
//! of `isWithinDir`/`isSameOrUnder` (:86-108).

use std::path::{Component, Path, PathBuf};

/// `path` with `.` and empty segments dropped and each `..` taking off the segment before it, as `path.resolve`
/// does; `..` at a filesystem root stays at the root, and a relative path keeps the leading `..` it cannot pop.
fn normalize(path: &Path) -> PathBuf {
    let mut out: Vec<Component> = Vec::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => match out.last() {
                Some(Component::Normal(_)) => {
                    out.pop();
                }
                Some(Component::RootDir | Component::Prefix(_)) => {}
                _ => out.push(c),
            },
            _ => out.push(c),
        }
    }
    out.iter().collect()
}

/// The root joined with `path` (an absolute `path` replaces the root) and normalized, when it is the normalized
/// root itself or lies under it by whole components (`/r2/x` is not under `/r`); `None` when it escapes.
///
/// Purely lexical: no filesystem call, so a symlink is not followed. The fork's resolution `fileExists` probe
/// (resolution/index.ts:1015-1045, #1631) uses it because it is a per-candidate hot path where the realpath check
/// cost ~70x, and because indexing follows in-root symlinks whose targets are outside the root (#935); only a `..`
/// escape is refused. Both sides are normalized, so a relative root behaves as an absolute one.
pub(super) fn lexical_path_within_root(root: &Path, path: &str) -> Option<PathBuf> {
    let root = normalize(root);
    let resolved = normalize(&root.join(path));
    let under = resolved
        .strip_prefix(&root)
        .is_ok_and(|rest| rest.components().all(|c| matches!(c, Component::Normal(_))));
    under.then_some(resolved)
}
