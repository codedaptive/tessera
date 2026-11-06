//! `list_git_ignored_directories`: the ignored, untracked folders git reports for a root.

use std::path::Path;

use crate::extract::discover::is_whole_cwd_entry;
use crate::extract::discover::normalize_path;
use crate::extract::discover::run_git;

/// The fork's `listGitIgnoredDirectories`: `git ls-files -o -i --exclude-standard --directory` from `root`, each entry
/// relative to `root` (git prints paths relative to its working directory, also when `root` is a subfolder of the
/// repo) with a trailing slash. `ScopeIgnore` uses them as literal paths, so nested `.gitignore` effects prune the
/// same folders the indexer skips. The whole-directory entry is left out; any failure gives none.
pub(in crate::extract::discover) fn list_git_ignored_directories(root: &Path) -> Vec<String> {
    let root_arg = root.to_string_lossy();
    let args = ["-C", &root_arg, "ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"];
    let Some(out) = run_git(root, &args) else {
        return Vec::new();
    };
    out.split('\0')
        .filter(|raw| !is_whole_cwd_entry(raw))
        .map(|raw| {
            let entry = normalize_path(raw);
            if entry.ends_with('/') { entry } else { format!("{entry}/") }
        })
        .collect()
}
