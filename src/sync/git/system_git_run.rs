//! `SystemGit`'s `Git` impl: spawn git, bounded in time, in a clean environment.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::{Git, GitAnswer, SystemGit};
use crate::shared::git::{git_env_removes, GitEnvPolicy};

/// Bound on every git call, as the fork bounds each of its own: a server thread waits on these, and a git stuck on
/// a lock or a network filesystem must not hold it (or a liveness watchdog's patience) indefinitely.
const GIT_TIMEOUT: Duration = Duration::from_secs(5);

/// How often a running git is checked for exit. Short against the 5 s bound, long enough not to spin a core.
const POLL: Duration = Duration::from_millis(5);

impl Git for SystemGit {
    fn run(&self, cwd: &Path, args: &[&str]) -> GitAnswer {
        let mut command = Command::new("git");
        command.args(args).current_dir(cwd).env("LC_ALL", "C");
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        for (name, _) in std::env::vars_os() {
            if git_env_removes(GitEnvPolicy::Lifecycle, &name.to_string_lossy()) {
                command.env_remove(&name);
            }
        }
        let Ok(child) = command.spawn() else {
            return GitAnswer::Unavailable;
        };
        wait_bounded(child)
    }
}

/// Waits for `child` up to `GIT_TIMEOUT`, reading its pipes on their own threads so a large output cannot fill a
/// pipe and stall git before it exits. Past the bound git is killed and the answer is `Unavailable`.
fn wait_bounded(mut child: Child) -> GitAnswer {
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());
    let deadline = Instant::now() + GIT_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(POLL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return GitAnswer::Unavailable;
            }
        }
    };
    let out = stdout.join().unwrap_or_default();
    let err = stderr.join().unwrap_or_default();
    if status.success() {
        GitAnswer::Ok(out.trim().to_string())
    } else {
        GitAnswer::Exit { status: status.code(), stderr: err }
    }
}

/// Reads one pipe to its end on a new thread; lossy UTF-8, as git paths are printed as bytes.
fn drain<R: Read + Send + 'static>(pipe: Option<R>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}
