//! `read_git_exclude_extra_patterns`: git's root-relative excludes that are not the root `.gitignore`.

use std::path::{Path, PathBuf};

use crate::extract::discover::read_gitignore_patterns;
use crate::extract::discover::resolve_git_dir;
use crate::extract::discover::run_git;

/// The fork's `readGitExcludeExtraPatterns`: the lines of `.git/info/exclude` (when `root` has its own `.git`) and of
/// the file `core.excludesFile` names (a leading `~/` expanded as git does). Same semantics as the root `.gitignore`,
/// so they join it in `build_default_ignore`; without them the walk's scope would differ from
/// `git ls-files --exclude-standard`.
pub(in crate::extract::discover) fn read_git_exclude_extra_patterns(root: &Path) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(git_dir) = resolve_git_dir(root) {
        let exclude = git_dir.join("info").join("exclude");
        if exclude.exists() {
            lines.extend(read_gitignore_patterns(&exclude));
        }
    }
    let root_arg = root.to_string_lossy();
    if let Some(configured) = run_git(root, &["-C", &root_arg, "config", "--get", "core.excludesFile"]) {
        let configured = configured.trim();
        if !configured.is_empty() {
            let path = expand_user_path(configured);
            if path.exists() {
                lines.extend(read_gitignore_patterns(&path));
            }
        }
    }
    lines
}

/// A leading `~` or `~/` expanded to the home directory, as git does for `core.excludesFile`.
fn expand_user_path(path: &str) -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    match (path, home) {
        ("~", Some(home)) => home,
        (_, Some(home)) if path.starts_with("~/") => home.join(&path[2..]),
        _ => PathBuf::from(path),
    }
}
