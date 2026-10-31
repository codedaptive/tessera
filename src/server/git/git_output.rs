//! One bounded git call: stdout of `git <args>` run in a directory, or nothing.

use super::{git_env_removes, GitEnvPolicy};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Bound on every git call. A tool call waits on these, and a hung git must not hold it indefinitely (the
/// fork bounds the same calls at 5 s).
const GIT_TIMEOUT: Duration = Duration::from_secs(5);

/// How often a running git is checked for exit. Short against the usual few milliseconds of `rev-parse`.
const POLL: Duration = Duration::from_millis(2);

/// stdout of `git <args>` run in `cwd`, trimmed, with the variables `policy` names removed from the inherited
/// environment. None on any failure: git missing, `cwd` not a directory, a non-zero exit, output that is not
/// UTF-8, or no exit within the bound (the process is then killed). Empty output is `Some("")`.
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
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < GIT_TIMEOUT => std::thread::sleep(POLL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let bytes = reader.join().ok()?.ok()?;
    if !status.success() {
        return None;
    }
    String::from_utf8(bytes).ok().map(|s| s.trim().to_string())
}
