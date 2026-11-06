//! `Git`: the one seam every git call of the sync module goes through.

use std::path::Path;

use super::GitAnswer;

/// Runs `git <args>` in `cwd` and says what happened. `SystemGit` runs the real binary; tests hand in a fake that
/// answers from a table, so the logic over git's answers needs no real repository.
pub trait Git {
    /// The outcome of `git <args>` run with `cwd` as its working directory.
    fn run(&self, cwd: &Path, args: &[&str]) -> GitAnswer;
}
