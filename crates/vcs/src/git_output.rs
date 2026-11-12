//! One bounded git call: stdout of `git <args>` run in a directory, or nothing.

use super::git_reply::GitReply;
use super::git_run::git_run;
use super::GitEnvPolicy;
use std::path::Path;

/// stdout of `git <args>` run in `cwd`, trimmed, with the variables `policy` names removed from the inherited
/// environment (the spawn is `git_run`). None on any failure: git missing, `cwd` not a directory, a non-zero exit,
/// output that is not UTF-8, or a git given up on by `wait_bounded` (stalled, or running past its cap; it is then
/// killed). Empty output is `Some("")`.
pub fn git_output(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> Option<String> {
    match git_run(cwd, args, policy) {
        GitReply::Ok(bytes) => String::from_utf8(bytes).ok().map(|s| s.trim().to_string()),
        _ => None,
    }
}
