//! `SystemGit` with a caller-supplied bound, in the lifecycle's clean environment.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::{GitAnswer, SystemGit};
use ::shared::git::git_env_removes;
use ::shared::git::GitEnvPolicy;

/// How often a running git is checked for exit. Short against the production 5 s bound, long enough not to spin
/// a core.
const POLL: Duration = Duration::from_millis(5);

impl SystemGit {
    /// Runs git with `bound`. Production paths go through `Git::run` at `GIT_TIMEOUT` (5 s); this method serves
    /// callers needing another bound, such as test fixtures under load.
    /// Kept beside the Vcs entry points for callers outside sync until r24-vcs-sync-remove deletes it (S-102).
    pub fn run_within(&self, cwd: &Path, args: &[&str], bound: Duration) -> GitAnswer {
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
        wait_bounded(child, bound)
    }
}

/// Polls `child` until it exits or `bound` expires, draining its pipes on separate threads so large output does not
/// stall git. On timeout or a polling error, attempts to kill and reap it and returns `Unavailable`.
fn wait_bounded(mut child: Child, bound: Duration) -> GitAnswer {
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());
    let deadline = Instant::now() + bound;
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
