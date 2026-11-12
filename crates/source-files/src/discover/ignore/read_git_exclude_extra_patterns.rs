//! `read_git_exclude_extra_patterns`: git's root-relative excludes that are not the root `.gitignore`.

use std::path::Path;

use crate::discover::read_gitignore_patterns;
use crate::discover::resolve_git_dir;
use vcs::{GitVcs, Vcs};

/// The fork's `readGitExcludeExtraPatterns`: the lines of `.git/info/exclude` (when `root` has its own `.git`) and of
/// the file `core.excludesFile` names (a leading `~` or `~/` expanded by `vcs` from `HOME`). Same semantics as the
/// root `.gitignore`, so they join it in `build_default_ignore`; without them the walk's scope would differ from
/// `git ls-files --exclude-standard`.
pub(in crate::discover) fn read_git_exclude_extra_patterns(root: &Path) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(git_dir) = resolve_git_dir(root) {
        let exclude = git_dir.join("info").join("exclude");
        if exclude.exists() {
            lines.extend(read_gitignore_patterns(&exclude));
        }
    }
    for path in GitVcs::default().ignore_rule_files(root).unwrap_or_default() {
        if path.exists() {
            lines.extend(read_gitignore_patterns(&path));
        }
    }
    lines
}
