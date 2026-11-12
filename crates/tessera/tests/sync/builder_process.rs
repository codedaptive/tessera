//! The builder as a process, through `BuilderClient`, on temp repositories: the client spawns the builder (this test
//! binary run on `builder_child`, which calls `run_builder`) and an `ensure` of a fresh repository goes `building`, then
//! `ready`, the locks naming the builder's pid; a builder killed with SIGKILL is restarted after the backoff, a request
//! made while it is down waits for the new one and is answered, and the held roots are taken up again with no
//! further call; closing the pipe while a cold build is held at its start waits for that job: a request queued
//! behind it is answered "stopping" before the build is let go, and the builder exits 0 only after the build ends;
//! a zero-grace close exits 0 and removes `builder.pid` even before its job ends. A fence taken through the client
//! refuses a second lease with the builder's message, and `unfence` removes `rebuild.pid` so another lease can be
//! taken. The hang watchdog the pipe-close
//! test runs under kills a child that outlives its bound and leaves alone one whose watchdog was cancelled.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use ::builder_process::run_builder;
use ::builder_process::BuilderClient;
use ::builder_process::BuilderClientTimings;
use ::builder::BuilderQueue;
use ::builder::EnsureOutcome;
use ::builder::FenceKind;
use ::builder::QueueState;
use ::builder::SystemClock;
use ::builder::BUILDER_QUEUE_FILENAME;
use ::builder::REBUILD_IN_PROGRESS_MESSAGE;
use ::host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE};
use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{
    builder_log, builder_pid_file, client_options, index, job_ended_ok, process_options, queue_lease_free,
    spawn_builder, wait_until, writer_pid, BUILDER_STATE_DIR, LIMIT,
};
use crate::support::{temp_tree, write};
use crate::test_child::TestChild;
use crate::test_client::TestClient;

// Only the pipe-close test's child gets this path; each cold build it runs is held at its start until the parent
// creates the file.
const COLD_BUILD_GATE: &str = "TESSERA_BUILDER_PROCESS_TEST_COLD_BUILD_GATE";

#[test]
fn the_client_spawns_the_builder_and_ensure_goes_building_then_ready() {
    let tree = temp_tree("builder-process");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(client_options(&state, Duration::from_secs(20)));
    let client = guard.client.as_ref().unwrap();

    assert_eq!(client.ensure(&root, None), EnsureOutcome::Building { root: root.clone() });
    assert!(wait_until(|| job_ended_ok(&state, "cold-build", &root)), "{:?}", builder_log(&state));
    assert_eq!(client.ensure(&root, None), EnsureOutcome::Ready { root: root.clone() });
    client.caught_up(&root);
    let pid = client.pid().expect("the builder runs");
    assert_ne!(pid, std::process::id());
    assert_eq!(writer_pid(&repo), Some(pid), "the builder holds writer.pid");
    assert_eq!(builder_pid_file(&state), Some(u64::from(pid)), "builder.pid names it");
    assert!(wait_until(|| client.freshness(&root).is_some_and(|f| f.watching)));

    client.stop();
    assert_eq!(client.pid(), None);
    assert_eq!(writer_pid(&repo), None, "the builder let go on its way out");
    assert_eq!(builder_pid_file(&state), None);
}

// slow: the killed builder's queue lease lapses within the builder lease's 3 s TTL; its replacement waits that out
// before saying `ready`, then takes the held roots again.
#[test]
fn a_killed_builder_is_restarted_answers_the_request_that_waited_and_holds_the_roots_again() {
    let tree = temp_tree("builder-process-kill");
    let (a, b, state) = (tree.root.join("a"), tree.root.join("b"), tree.root.join("state"));
    write(&a, "src/a.rs", "pub fn a() {}\n");
    write(&b, "src/b.rs", "pub fn b() {}\n");
    index(&a);
    index(&b);
    let (root_a, root_b) = (a.to_string_lossy().into_owned(), b.to_string_lossy().into_owned());
    // The default up wait: it covers the replacement's wait for the dead builder's queue lease.
    let guard = TestClient::start(client_options(&state, BuilderClientTimings::default().up_wait));
    let client = guard.client.as_ref().unwrap();
    assert_eq!(client.ensure(&root_a, None), EnsureOutcome::Ready { root: root_a.clone() });
    assert_eq!(client.ensure(&root_b, None), EnsureOutcome::Ready { root: root_b.clone() });
    client.caught_up(&root_a);
    let killed = client.pid().unwrap();
    assert_eq!(writer_pid(&a), Some(killed));

    assert!(Command::new("kill").args(["-9", &killed.to_string()]).status().unwrap().success());
    assert!(wait_until(|| client.pid() != Some(killed)), "the client saw the exit");
    // The replacement is not up before the dead lease lapses: this request waits for it, then is answered.
    assert_eq!(client.ensure(&root_b, None), EnsureOutcome::Ready { root: root_b.clone() });
    let replacement = client.pid().expect("a new builder runs");
    assert_ne!(replacement, killed);

    assert!(wait_until(|| writer_pid(&a) == Some(replacement)), "root a is held again with no further call");
    assert!(wait_until(|| client.freshness(&root_a).is_some()));
    assert_eq!(builder_pid_file(&state), Some(u64::from(replacement)), "the dead builder's lock was taken over");
}

// Hang guard far above load for a builder child's stdout and exit, and for a cancelled watchdog to finish.
// For the child waits, the watchdog attempts a kill on timeout so a blocked read or wait can return and fail.
const CHILD_HANG: Duration = Duration::from_secs(600);

/// Attempts to send SIGKILL to `pid` once `bound` passes with nothing sent on the returned sender and the sender
/// still alive; a send or a drop cancels it. Returns the watchdog thread, whose result says whether it attempted the
/// kill, and a receiver that disconnects as the thread ends, so a test can bound its wait before joining
/// (`JoinHandle::join` takes no timeout).
fn kill_after(pid: u32, bound: Duration) -> (mpsc::Sender<()>, JoinHandle<bool>, mpsc::Receiver<()>) {
    let (cancel, cancelled) = mpsc::channel();
    let (finished, ended) = mpsc::channel::<()>();
    let thread = std::thread::spawn(move || {
        let _finished = finished;
        if let Err(RecvTimeoutError::Timeout) = cancelled.recv_timeout(bound) {
            eprintln!("hang guard: child pid {pid} neither answered nor exited in {bound:?}; killing it");
            let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
            return true;
        }
        false
    });
    (cancel, thread, ended)
}

/// Polls `child` every 25 ms until it exits or `bound` has elapsed, returning its status or `None`.
/// Polling bounds the wait because the watchdog's kill attempt may not make the child exit.
fn exit_within(child: &mut TestChild, bound: Duration) -> Option<ExitStatus> {
    let deadline = Instant::now() + bound;
    loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            return Some(status);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[test]
fn the_hang_watchdog_kills_a_child_that_outlives_its_bound() {
    let mut child = TestChild(Command::new("sleep").arg("60").spawn().unwrap());
    let _watchdog = kill_after(child.0.id(), Duration::from_millis(50));

    let status = exit_within(&mut child, LIMIT).expect("the watchdog killed the child within LIMIT");
    assert_eq!((status.code(), status.signal()), (None, Some(9)), "the child died of SIGKILL: {status:?}");
}

#[test]
fn a_cancelled_watchdog_leaves_the_child_alone() {
    let mut child = TestChild(Command::new("sleep").arg("60").spawn().unwrap());
    // A bound far above load gives a scheduler-delayed cancellation time to arrive before the timeout.
    // If cancellation is ignored, the watchdog attempts a kill at `LIMIT`, within the `CHILD_HANG` guard.
    let (cancel, watchdog, ended) = kill_after(child.0.id(), LIMIT);
    drop(cancel);

    // Disconnection marks the watchdog's exit path, after any kill attempt; joining checks its result and panic status.
    assert_eq!(ended.recv_timeout(CHILD_HANG), Err(RecvTimeoutError::Disconnected), "hang guard: the watchdog ran on");
    assert!(!watchdog.join().expect("the watchdog thread panicked"), "the cancelled watchdog sent no kill");
    assert_eq!(child.0.try_wait().unwrap(), None, "the cancelled watchdog left it running");
}

#[test]
fn closing_the_pipe_makes_run_builder_exit_zero_after_its_running_job() {
    // Hang guard only: stop wakes on the runner's completion, so the job does not race the production grace.
    const EXIT_GRACE_MS: &str = "600000";
    let tree = temp_tree("builder-process-close");
    let (repo, state, gate) = (tree.root.join("repo"), tree.root.join("state"), tree.root.join("release-cold-build"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let mut child = spawn_builder(&state, Some(EXIT_GRACE_MS), &[(COLD_BUILD_GATE, &gate)]);
    let watchdog = kill_after(child.0.id(), CHILD_HANG);
    let mut stdin = child.0.stdin.take().unwrap();
    let mut lines = BufReader::new(child.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.by_ref().any(|l| l.contains("\"op\":\"ready\"")), "the builder said ready");

    writeln!(stdin, "{}", serde_json::json!({ "id": 1, "op": "ensure", "projectPath": repo })).unwrap();
    let building = lines.by_ref().find(|l| l.contains("\"id\":1")).expect("ensure is answered");
    assert!(building.contains("\"kind\":\"building\""), "{building}");
    assert!(wait_until(|| builder_log(&state).iter().any(|l| l.contains(" job start cold-build "))));
    // The cold build holds the runner, so this window's steps stay queued and their waiter is still waiting when
    // the pipe closes.
    writeln!(stdin, "{}", serde_json::json!({ "id": 2, "op": "runMaintenance" })).unwrap();
    drop(stdin);
    let stopping = lines.by_ref().find(|l| l.contains("\"id\":2")).expect("runMaintenance is answered");
    assert!(stopping.contains("\"ok\":false") && stopping.contains("the index builder is stopping"), "{stopping}");
    assert!(!job_ended_ok(&state, "cold-build", &root), "the build is still held: {:?}", builder_log(&state));
    // That reply exists only once stop has set `stopping` and woken the waiters; stop then parks until the runner
    // is done (builder_service_stop.rs:33-38), which it marks only after the running job ends (run_jobs.rs:46).
    // So the build is let go while shutdown is already waiting on it.
    std::fs::write(&gate, "").unwrap();

    assert_eq!(child.0.wait().unwrap().code(), Some(0));
    drop(watchdog);
    assert!(job_ended_ok(&state, "cold-build", &root), "the running job ended before the exit: {:?}", builder_log(&state));
    assert_eq!(builder_pid_file(&state), None, "builder.pid is removed on the way out");
}

#[test] // slow: the child cold-builds a large repository before the pipe closes.
fn a_request_still_waiting_when_the_grace_runs_out_exits_zero_and_removes_builder_pid() {
    let tree = temp_tree("builder-process-grace");
    let (big, small, state) = (tree.root.join("big"), tree.root.join("small"), tree.root.join("state"));
    for n in 0..400 {
        write(&big, &format!("src/m{n}.rs"), &format!("pub fn f{n}() {{ g{n}(); }}\npub fn g{n}() {{}}\n"));
    }
    write(&small, "src/a.rs", "pub fn a() {}\n");
    index(&small);
    let mut child = spawn_builder(&state, Some("0"), &[]);
    let mut stdin = child.0.stdin.take().unwrap();
    let mut lines = BufReader::new(child.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.by_ref().any(|l| l.contains("\"op\":\"ready\"")));
    writeln!(stdin, "{}", serde_json::json!({ "id": 1, "op": "ensure", "projectPath": big })).unwrap();
    assert!(wait_until(|| builder_log(&state).iter().any(|l| l.contains(" job start cold-build "))));
    // The hold of `small` opens with a job queued behind the running cold build, so this ensure is still waiting
    // when the pipe closes and the zero grace is over.
    writeln!(stdin, "{}", serde_json::json!({ "id": 2, "op": "ensure", "projectPath": small })).unwrap();
    drop(stdin);

    assert_eq!(child.0.wait().unwrap().code(), Some(0));
    let big_root = big.to_string_lossy().into_owned();
    assert!(!job_ended_ok(&state, "cold-build", &big_root), "it exited before the job ended: {:?}", builder_log(&state));
    // The fork removes builder.pid on shutdown (main.ts:157-161).
    assert_eq!(builder_pid_file(&state), None, "builder.pid is removed on the way out");
}

#[test]
fn a_real_builder_answers_clean_up_queue_with_zero_removed_and_keeps_its_queue() {
    let tree = temp_tree("builder-process-clean-up");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(client_options(&state, Duration::from_secs(20)));
    let client = guard.client.as_ref().unwrap();
    assert_eq!(client.ensure(&root, None), EnsureOutcome::Ready { root: root.clone() });
    client.caught_up(&root);

    assert_eq!(client.clean_up_queue(), Ok(0));

    // The finished catch-up job's row is not visible through the public `BuilderQueue`; the file and the empty
    // queue a next builder reopens are.
    client.stop();
    // The child can exit while its bounded teardown still holds the queue; the lease is free once released or past
    // the TTL.
    assert!(
        wait_until(|| queue_lease_free(&state)),
        "the builder child released its queue lease: {:?}",
        builder_log(&state)
    );
    assert!(state.join(BUILDER_QUEUE_FILENAME).is_file(), "the queue file stays");
    let reopened = BuilderQueue::open(&state, Arc::new(SystemClock)).unwrap();
    assert_eq!(reopened.state(), QueueState::default(), "no finished job comes back to run");
}

/// Runs `check` on a client of a real builder and a fresh repository, under the hang guard.
fn client_fence_with_real_builder(check: impl FnOnce(&BuilderClient, &Path) + Send + 'static) {
    let (done, observed) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let tree = temp_tree("builder-process-fence");
        let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let guard = TestClient::start(client_options(&state, Duration::from_secs(20)));
        check(guard.client.as_ref().unwrap(), &repo);
        drop(guard);
        let _ = done.send(());
    });
    let completed = observed.recv_timeout(LIMIT);
    if !matches!(completed, Err(RecvTimeoutError::Timeout)) {
        worker.join().unwrap();
    }
    assert!(completed.is_ok(), "builder fence scenario exceeded the hang guard");
}

#[test]
fn client_fence_real_builder_refuses_a_second_lease_with_verbatim_message() {
    // Fork client.ts:174-182.
    client_fence_with_real_builder(|client, repo| {
        let root = repo.to_str().unwrap();
        assert_eq!(client.fence(root, FenceKind::Index), Ok(()));
        assert_eq!(
            client.fence(root, FenceKind::Index),
            Err(WatchSyncError::Failed("Another index rebuild is already in progress.".into()))
        );
        assert_eq!(REBUILD_IN_PROGRESS_MESSAGE, "Another index rebuild is already in progress.");
    });
}

#[test]
fn client_fence_unfence_removes_rebuild_pid_and_allows_another_lease() {
    // Fork client.ts:202-214.
    client_fence_with_real_builder(|client, repo| {
        let root = repo.to_str().unwrap();
        let lock = writer_pid_path(repo, REBUILD_LOCK_FILE);
        assert_eq!(client.fence(root, FenceKind::Index), Ok(()));
        assert!(lock.is_file(), "the fence took rebuild.pid");
        client.unfence(root);
        assert!(!lock.exists(), "unfence returned only after removing rebuild.pid");
        assert_eq!(client.fence(root, FenceKind::Index), Ok(()));
        client.unfence(root);
    });
}

/// The builder process of the tests above: `run_builder` on this process's stdin and stdout, its exit code this
/// process's. Does nothing when run without the state folder they give it. Given a gate path in `COLD_BUILD_GATE`,
/// it writes each cold build's start line to `builder.log`, then holds that job until the gate file exists.
#[test]
#[ignore = "the builder process the builder_process tests start"]
fn builder_child() {
    let Ok(state_dir) = std::env::var(BUILDER_STATE_DIR) else { return };
    let mut options = process_options(Path::new(&state_dir));
    if let Some(gate) = std::env::var_os(COLD_BUILD_GATE) {
        let job_log = options.service.job_log.clone();
        // The runner writes a job's start line with the service lock released, right before running it
        // (run_jobs.rs:32-34), so waiting here holds the leased cold build. The gate is made by the parent, another
        // process with no event to wait on: this 25 ms poll is the only wait on it.
        options.service.job_log = Arc::new(move |line: &str| {
            job_log(line);
            while line.contains(" job start cold-build ") && !Path::new(&gate).is_file() {
                std::thread::sleep(Duration::from_millis(25));
            }
        });
    }
    let code = run_builder(std::io::stdin(), std::io::stdout(), options);
    std::process::exit(code);
}
