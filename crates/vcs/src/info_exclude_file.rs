//! `info_exclude_file`: where a working copy's own `info/exclude` file is.

use super::dot_git_entry::DotGitEntry;
use std::path::{Path, PathBuf};

/// `<git dir>/info/exclude` for `dir`, whether or not it exists: `dir/.git/info/exclude` for a `.git` folder; for a
/// pointer file, its target joined to `dir` (an absolute target replaces `dir`; no normalization), so a linked
/// worktree gives its per-worktree folder, which git does not read but the fork does (4fdda779
/// src/extraction/index.ts:499-512, :571; S-103); `None` when `dir` has no `.git` of its own or the pointer names
/// no target.
pub(crate) fn info_exclude_file(dir: &Path, entry: DotGitEntry) -> Option<PathBuf> {
    let git_dir = match entry {
        DotGitEntry::Folder => dir.join(".git"),
        DotGitEntry::Pointer(text) => dir.join(gitdir_target(&text)?),
        DotGitEntry::Absent => return None,
    };
    Some(git_dir.join("info").join("exclude"))
}

/// The trimmed target of the first line starting `gitdir:`, `None` when there is none or it is empty; as
/// crates/source-files/src/discover/git/gitdir_line.rs:5-8. A copy of it until a question-6 `Vcs` method lets
/// source-files drop its own, after sync's r24-vcs-sync-remove (S-106).
fn gitdir_target(text: &str) -> Option<&str> {
    let target = text.lines().find_map(|line| line.strip_prefix("gitdir:"))?.trim();
    (!target.is_empty()).then_some(target)
}
