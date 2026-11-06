//! `run_git`: one git command and its output.

use std::path::Path;
use std::process::{Command, Stdio};

/// `git <args>` run in `cwd`, its standard output (lossily UTF-8) when it exits 0, `None` when git is missing or the
/// command fails. Standard error is discarded and standard input is closed, as the fork's `execFileSync` calls set
/// them. The fork also gives each call a timeout (5 to 60 seconds); this waits for git to finish.
pub(in crate::extract::discover) fn run_git(cwd: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}
