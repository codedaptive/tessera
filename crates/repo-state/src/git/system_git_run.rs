//! `SystemGit`'s production `Git` impl: run git with the fixed server bound.

use std::path::Path;
use std::time::Duration;

use super::{Git, GitAnswer, SystemGit};

/// Bound on each `Git::run` call, as the fork bounds each of its own: a server thread waits on these, and a git stuck on
/// a lock or a network filesystem must not hold it (or a liveness watchdog's patience) indefinitely.
const GIT_TIMEOUT: Duration = Duration::from_secs(5);

impl Git for SystemGit {
    fn run(&self, cwd: &Path, args: &[&str]) -> GitAnswer {
        self.run_within(cwd, args, GIT_TIMEOUT)
    }
}
