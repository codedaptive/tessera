//! `Git`: the older git seam, one command at a time.

use std::path::Path;

use super::GitAnswer;

/// Runs `git <args>` in `cwd` and says what happened. `SystemGit` runs the real binary; tests hand in a fake that
/// answers from a table, so the logic over git's answers needs no real repository.
/// Kept beside the Vcs entry points for callers outside sync until r24-vcs-sync-remove deletes it (S-102).
pub trait Git {
    /// The outcome of `git <args>` run with `cwd` as its working directory.
    fn run(&self, cwd: &Path, args: &[&str]) -> GitAnswer;
}
