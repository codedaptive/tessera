use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use super::fake_git::temp_dir;
use super::{Git, GitAnswer, SystemGit};

#[test]
fn a_successful_call_returns_trimmed_stdout() {
    let answer = SystemGit.run(&std::env::temp_dir(), &["--version"]);
    let GitAnswer::Ok(out) = answer else { panic!("git --version: {answer:?}") };
    assert!(out.starts_with("git version"), "{out}");
    assert!(!out.ends_with('\n'));
}

#[test]
fn outside_a_repository_git_exits_128_in_english() {
    let dir = temp_dir("system-git");
    let answer = SystemGit.run(&dir, &["rev-parse", "--git-common-dir"]);
    match answer {
        GitAnswer::Exit { status, stderr } => {
            assert_eq!(status, Some(128));
            assert!(stderr.to_lowercase().contains("not a git repository"), "{stderr}");
        }
        other => panic!("expected exit 128, got {other:?}"),
    }
}

#[test]
fn a_missing_working_directory_is_unavailable() {
    let dir = temp_dir("system-git-missing");
    assert_eq!(SystemGit.run(&dir.join("gone"), &["--version"]), GitAnswer::Unavailable);
}

/// Exercises the production `Git::run` bound (GIT_TIMEOUT, 5 s) using a FIFO with no writer, which blocks git
/// until it is killed. The test expects `Unavailable` and at least 4 s elapsed, with a 60 s receive hang guard
/// (K-35, S-34, S-50). The floor leaves slack below 5 s; it does not assert the exact bound. The timeout clock
/// starts after the test clock, and scheduling can lengthen the measured time, so a shorter bound or an early
/// spawn or polling error could still pass under load.
#[cfg(unix)]
#[test]
// slow: waits out the production 5 s git bound by design (K-35, S-50)
fn run_waits_out_the_production_bound_before_answering_unavailable() {
    let dir = temp_dir("system-git-run-fifo");
    let made = std::process::Command::new("mkfifo").arg(dir.join("fifo")).status().expect("spawn mkfifo");
    assert!(made.success(), "mkfifo: {made}");
    let cwd = dir.to_path_buf();
    let (send, answered) = mpsc::channel();
    let started = Instant::now();
    thread::spawn(move || {
        let _ = send.send(SystemGit.run(&cwd, &["hash-object", "fifo"]));
    });
    let answer = answered.recv_timeout(Duration::from_secs(60)).expect("Git::run returned past its bound");
    assert_eq!(answer, GitAnswer::Unavailable);
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_secs(4), "Git::run gave up after {elapsed:?}, below the 4 s floor");
}
