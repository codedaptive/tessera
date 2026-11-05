use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::fake_git::temp_dir;
use super::{GitAnswer, SystemGit};

#[test]
fn a_generous_bound_answers_as_run_does() {
    let answer = SystemGit.run_within(&std::env::temp_dir(), &["--version"], Duration::from_secs(60));
    let GitAnswer::Ok(out) = answer else { panic!("git --version: {answer:?}") };
    assert!(out.starts_with("git version"), "{out}");
}

/// git opening a FIFO nobody writes to blocks in `open` as one process (no shell, no child), so killing it at the
/// bound leaves nothing behind. Without the bound the call would never return: the thread and its 60 s receive are
/// the hang guard, not a timing assertion (S-34).
#[cfg(unix)]
#[test]
fn a_git_that_cannot_finish_within_the_bound_is_unavailable() {
    let dir = temp_dir("run-within-fifo");
    let made = std::process::Command::new("mkfifo").arg(dir.join("fifo")).status().expect("spawn mkfifo");
    assert!(made.success(), "mkfifo: {made}");
    let cwd = dir.to_path_buf();
    let (send, answered) = mpsc::channel();
    thread::spawn(move || {
        let _ = send.send(SystemGit.run_within(&cwd, &["hash-object", "fifo"], Duration::from_millis(200)));
    });
    let answer = answered.recv_timeout(Duration::from_secs(60)).expect("run_within returned past its bound");
    assert_eq!(answer, GitAnswer::Unavailable);
}
