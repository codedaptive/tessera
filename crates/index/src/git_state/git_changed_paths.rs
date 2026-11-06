//! `git_changed_paths`: the paths below a root that git reports as changed in the working tree.

use std::collections::HashSet;
use std::path::Path;

use ::repo_state::Git;
use ::repo_state::GitAnswer;

/// The root-relative paths `git status` reports under `root` (modified, staged, deleted, renamed from and to,
/// unmerged, untracked), in git's order without repeats; `None` when git cannot answer (not a repository, git
/// missing or failing). The fork's `getGitChangedFiles` gives the same paths split by kind; every caller here takes
/// their union. Its descent into embedded repositories and its source-file filter are not done: an extra path only
/// adds a candidate the hash comparison settles.
///
/// Porcelain v2 is read because each of its entries starts with a type letter, which `GitAnswer`'s trimming of
/// stdout cannot damage (v1's first entry can start with a space). Paths come relative to the repository's top
/// and are made relative to `root` with git's own prefix for it.
pub fn git_changed_paths(git: &dyn Git, root: &Path) -> Option<Vec<String>> {
    let prefix = match git.run(root, &["rev-parse", "--show-prefix"]) {
        GitAnswer::Ok(prefix) => prefix,
        _ => return None,
    };
    let args = ["status", "--porcelain=v2", "-z", "--untracked-files=all", "--", "."];
    let GitAnswer::Ok(status) = git.run(root, &args) else {
        return None;
    };
    let (mut paths, mut seen) = (Vec::new(), HashSet::new());
    let mut entries = status.split('\0');
    while let Some(entry) = entries.next() {
        let path = match entry.as_bytes().first() {
            Some(b'1') => entry.splitn(9, ' ').nth(8),
            Some(b'u') => entry.splitn(11, ' ').nth(10),
            Some(b'?') => entry.get(2..),
            Some(b'2') => {
                // A rename or copy: the next entry is the path it came from, changed too.
                let to = entry.splitn(10, ' ').nth(9);
                if let Some(from) = entries.next() {
                    push(&mut paths, &mut seen, &prefix, from);
                }
                to
            }
            _ => None,
        };
        if let Some(path) = path {
            push(&mut paths, &mut seen, &prefix, path);
        }
    }
    Some(paths)
}

/// Adds `path` made relative to `prefix`, once; a path outside `prefix` or empty is left out.
fn push(paths: &mut Vec<String>, seen: &mut HashSet<String>, prefix: &str, path: &str) {
    match path.strip_prefix(prefix) {
        Some(rel) if !rel.is_empty() && seen.insert(rel.to_string()) => paths.push(rel.to_string()),
        _ => {}
    }
}
