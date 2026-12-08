//! `read_git_exclude_extra_patterns`: git's root-relative excludes that are not the root `.gitignore`.

use std::path::Path;

use crate::discover::read_gitignore_patterns;
use crate::discover::read_rule_file_patterns;
use ccvcslib::{GitVcs, Vcs};

/// The fork's `readGitExcludeExtraPatterns`: the lines of the files `ignore_rule_files` gives, in its order.
/// First `<git dir>/info/exclude`, which comes only when `root` has its own `.git` entry; for a linked worktree it
/// is the per-worktree file the fork reads (4fdda779 src/extraction/index.ts:499-512, :569-571; S-103). Then the
/// file `core.excludesFile` names (a leading `~` or `~/` expanded by `ccvcslib` from `HOME`). A file that doesn't exist
/// is skipped. Same semantics as the root `.gitignore`, so they join it in `build_default_ignore`; without them the
/// walk's scope would differ from `git ls-files --exclude-standard`.
pub(in crate::discover) fn read_git_exclude_extra_patterns(root: &Path) -> Vec<String> {
    read_rule_file_patterns(GitVcs::default().ignore_rule_files(root).unwrap_or_default(), |path| {
        path.exists().then(|| read_gitignore_patterns(path))
    })
}
