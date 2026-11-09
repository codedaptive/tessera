//! Fixture hang guard for real git under machine load (S-34), not a bound under test.

use ::repo_state::{GitAnswer, SystemGit};
use std::path::Path;
use std::time::Duration;

// SystemGit's 5 s production bound can fail real-git fixtures under machine load.
const REAL_GIT_HANG_GUARD: Duration = Duration::from_secs(60);

pub(crate) struct PatientGit;

impl ::repo_state::Git for PatientGit {
    fn run(&self, cwd: &Path, args: &[&str]) -> GitAnswer {
        SystemGit.run_within(cwd, args, REAL_GIT_HANG_GUARD)
    }
}
