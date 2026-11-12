//! `classify_git_dir`: what a directory's `.git` entry makes it, for embedded-repo discovery.

use std::fs;
use std::path::Path;

use crate::discover::GitDirKind;
use crate::discover::gitdir_target;

/// The fork's `classifyGitDir`. A `.git` directory is an embedded clone. A `.git` pointer file is a worktree when it
/// points into some repo's `.git/worktrees/<name>` or a submodule's `.git/modules/<module>/worktrees/<name>` (either
/// separator), and an embedded repo otherwise (a submodule checkout). An unreadable pointer falls back to `Embedded`,
/// as the fork's does.
/// Its `gitdir:` parse (`gitdir_target`, gitdir_line.rs) is still a copy of vcs's because of S-106; it becomes a
/// `Vcs` method under question 6 (nested repositories) in a later orchestrator work order.
pub(in crate::discover) fn classify_git_dir(dir: &Path) -> GitDirKind {
    let git = dir.join(".git");
    let Ok(metadata) = fs::metadata(&git) else {
        return GitDirKind::None;
    };
    if metadata.is_dir() {
        return GitDirKind::Embedded;
    }
    if !metadata.is_file() {
        return GitDirKind::None;
    }
    let text = fs::read_to_string(&git).unwrap_or_default();
    match gitdir_target(&text) {
        Some(target) if points_into_worktrees(target) => GitDirKind::Worktree,
        _ => GitDirKind::Embedded,
    }
}

/// The fork's `(^|[\\/])\.git[\\/](modules[\\/][^\\/]+[\\/])?worktrees[\\/]`: a `.git` path segment followed by
/// `worktrees`, or by `modules`, one module name and `worktrees`.
fn points_into_worktrees(target: &str) -> bool {
    let segments: Vec<&str> = target.split(['/', '\\']).collect();
    // `worktrees` must be followed by a separator, so it is never the last segment.
    let before_last = segments.len().saturating_sub(1);
    (0..before_last).any(|i| {
        segments[i] == ".git"
            && (segments.get(i + 1) == Some(&"worktrees") && i + 1 < before_last
                || segments.get(i + 1) == Some(&"modules")
                    && segments.get(i + 2).is_some_and(|name| !name.is_empty())
                    && segments.get(i + 3) == Some(&"worktrees")
                    && i + 3 < before_last)
    })
}
