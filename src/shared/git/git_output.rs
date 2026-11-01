//! One bounded git call: stdout of `git <args>` run in a directory, or nothing.

use super::{git_env_removes, wait_bounded, GitEnvPolicy};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

/// How long a git call may stay stuck (waiting on something, not ready to run, using no CPU) before it is
/// taken as hung and killed. A tool call waits on these, and a hung git must not hold it indefinitely (the
/// fork bounds the same calls at 5 s of wall time; 10 s of no progress is a hung git, and leaves room for a kernel
/// wait under extreme load).
const GIT_STALL: Duration = Duration::from_secs(10);

/// Bound on a git call that keeps working: generous, since a starved machine (a test run reniced under a
/// full load) can stretch a 30 ms `rev-parse` to seconds, yet a git spinning in a loop still ends.
const GIT_CAP: Duration = Duration::from_secs(60);

/// stdout of `git <args>` run in `cwd`, trimmed, with the variables `policy` names removed from the inherited
/// environment. None on any failure: git missing, `cwd` not a directory, a non-zero exit, output that is not
/// UTF-8, or a git given up on by `wait_bounded` (stalled `GIT_STALL`, or running past `GIT_CAP`; it is then
/// killed). Empty output is `Some("")`.
pub fn git_output(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> Option<String> {
    let mut command = Command::new("git");
    command
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for (name, _) in std::env::vars_os() {
        if let Some(text) = name.to_str() {
            if git_env_removes(policy, text) {
                command.env_remove(&name);
            }
        }
    }
    let mut child = command.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    // Read on a thread so a chatty git cannot fill the pipe and stall while this thread waits for its exit.
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).map(|_| bytes)
    });
    let Some(status) = wait_bounded(&mut child, GIT_STALL, GIT_CAP) else {
        // Said on stderr (the server's log), since the caller can only read the missing answer as "not in git".
        eprintln!(
            "[CodeGraph MCP] git {} in {} was stopped: stuck for {} s or running for {} s.",
            args.join(" "),
            cwd.display(),
            GIT_STALL.as_secs(),
            GIT_CAP.as_secs()
        );
        return None;
    };
    let bytes = reader.join().ok()?.ok()?;
    if !status.success() {
        return None;
    }
    String::from_utf8(bytes).ok().map(|s| s.trim().to_string())
}
