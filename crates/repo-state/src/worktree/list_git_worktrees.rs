//! `list_git_worktrees`: every working tree of a folder's repository, with its HEAD commit.

use std::path::Path;

use super::GitWorktreeEntry;
use ::shared::git::canonical_path;
use ::shared::git::nearest_existing_directory;
use crate::Git;
use crate::GitAnswer;

/// The fork's `listGitWorktrees`: the main checkout and each linked worktree (prunable ones whose folder is gone
/// included), in git's order, from `git worktree list --porcelain`. `None` when `dir` is not in a repository or
/// git failed.
pub fn list_git_worktrees(git: &dyn Git, dir: &Path) -> Option<Vec<GitWorktreeEntry>> {
    let cwd = nearest_existing_directory(dir)?;
    let GitAnswer::Ok(out) = git.run(&cwd, &["worktree", "list", "--porcelain"]) else {
        return None;
    };
    Some(parse_porcelain(&out))
}

/// One block per worktree, blank-line separated, starting with `worktree <path>`; `HEAD <sha>` follows unless the
/// entry is bare.
fn parse_porcelain(out: &str) -> Vec<GitWorktreeEntry> {
    let mut entries: Vec<GitWorktreeEntry> = Vec::new();
    let mut in_block = false;
    for line in out.lines() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(path) = line.strip_prefix("worktree ") {
            entries.push(GitWorktreeEntry { path: canonical_path(Path::new(path)), head: None });
            in_block = true;
        } else if line.is_empty() {
            in_block = false;
        } else if let (true, Some(current)) = (in_block, entries.last_mut()) {
            if let Some(head) = line.strip_prefix("HEAD ") {
                let head = head.trim();
                current.head = (!head.is_empty()).then(|| head.to_string());
            } else if line == "bare" {
                current.head = None;
            }
        }
    }
    entries
}
