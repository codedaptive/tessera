use super::{builder_service_stop, builder_test_support, ensure_root, take_stop_graces, FenceKind};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use super::builder_test_support::{indexed_repo, recorded, service, LONG};
use super::BuilderService;
use super::caught_up::caught_up;
use super::hold_root::hold_root;
use super::sync_root::sync_root;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::watch_sync::WatchSyncError;

#[test]
fn hold_teardown_bound_is_two_seconds() {
    assert_eq!(super::builder_service_stop::HOLD_TEARDOWN, Duration::from_secs(2));
}

mod integration {
    use super::*;

    #[test]
    fn stop_releases_every_hold_and_refuses_what_comes_after() {
        let root = indexed_repo("service-stop-repo");
        let (service, _) = service("service-stop");
        let key = root.to_string_lossy().into_owned();
        hold_root(&service.shared, &root);
        caught_up(&service.shared, &key);
        service.stop(Duration::from_secs(5));
        // LONG is only a hang guard: a job still running on the root leaves it held, so the guard fails loudly.
        let limit = Instant::now() + LONG;
        let mut state = service.shared.lock();
        while !state.holds.is_empty() || read_writer_lock(&root, WRITER_LOCK_FILE).is_some() || !state.runner_done {
            let left = limit.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "service teardown did not finish within LONG");
            state = service.shared.wait(state, left);
        }
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
        assert!(state.holds.is_empty());
        assert!(state.runner_done, "the runner ended");
        drop(state);
        assert_eq!(sync_root(&service.shared, &key), Err(WatchSyncError::Failed(format!("{key} is not held by the index builder"))));
        service.stop(Duration::ZERO);
    }

    // slow: opening the indexed repository and stopping its worker may take time under load.
    #[test]
    fn stopping_twice_and_dropping_logs_a_busy_root_only_once() {
        let root = indexed_repo("service-stop-once-repo");
        let mut recorded = recorded("service-stop-once", LONG);
        let original = recorded.options.watch_options.clone();
        let (entered, heard) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        recorded.options.watch_options = Arc::new(move || {
            entered.send(()).unwrap();
            blocked.lock().unwrap().recv_timeout(LONG).unwrap();
            original()
        });
        let service = BuilderService::start(recorded.options.clone()).unwrap();
        let shared = service.shared.clone();
        let worker_shared = shared.clone();
        let path = root.to_path_buf();
        let opening = std::thread::spawn(move || hold_root(&worker_shared, &path));
        heard.recv_timeout(LONG).unwrap();
        service.stop(Duration::ZERO);
        service.stop(Duration::ZERO);
        drop(service);
        let expected = format!("{} is left held: its job is still running", root.display());
        let count = recorded.logs.all().iter().filter(|line| *line == &expected).count();
        release.send(()).unwrap();
        opening.join().unwrap();
        let deadline = Instant::now() + LONG;
        let mut state = shared.lock();
        while !state.runner_done {
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "runner did not finish after release");
            state = shared.wait(state, left);
        }
        drop(state);
        drop(shared);
        assert_eq!(count, 1, "stopping and Drop must log the busy root only once");
    }

    // slow: starting and stopping the service opens its persistent queue.
    #[test]
    fn ensure_after_stop_does_not_write_a_cold_build() {
        use super::builder_test_support::repo;
        use super::ensure_root::ensure_root;
        use crate::BuilderQueue;
        use crate::SystemClock;

        let root = repo("service-stopped-new-root");
        let recorded = recorded("service-stopped-new-root", LONG);
        let service = BuilderService::start(recorded.options.clone()).unwrap();
        service.stop(Duration::ZERO);
        let before = service.queue_state();
        let outcome = ensure_root(&service.shared, &root.to_string_lossy());
        let after = service.queue_state();
        let lines = recorded.jobs.all();
        // The un-joined runner and stop's teardown thread can hold the service's last Arc past drop(service), and
        // the queue's lease goes only with it, so the test releases the queue itself before reopening it. Safe:
        // no job is running and none is queued in this test, so no finish_job can reach the swapped-out queue.
        let spare = recorded.options.state_dir.join("spare");
        std::fs::create_dir_all(&spare).unwrap();
        let spare = BuilderQueue::open(&spare, Arc::new(SystemClock)).unwrap();
        drop(std::mem::replace(&mut service.shared.lock().queue, spare));
        drop(service);
        let queue = BuilderQueue::open(&recorded.options.state_dir, Arc::new(SystemClock)).unwrap();
        let reopened = queue.state();
        assert_eq!(after, before, "ensure after stop must not queue a cold build: {outcome:?}");
        assert_eq!(reopened.waiting, before.waiting, "no cold-build row may survive reopening");
        assert!(!lines.iter().any(|line| line.contains(" job start cold-build ")), "{lines:?}");
    }

    // slow: the retained watcher forces the two-second teardown deadline.
    #[test]
    fn blocked_watcher_teardown_returns_on_its_deadline_then_releases_the_hold() {
        use super::builder_service_stop::HOLD_TEARDOWN;
        let root = indexed_repo("service-stop-blocked-watch");
        let (service, _) = service("service-stop-blocked-watch");
        let key = root.to_string_lossy().into_owned();
        hold_root(&service.shared, &root);
        caught_up(&service.shared, &key);
        let watcher = service.shared.lock().holds[&key].watch.clone().expect("the root is watched");
        assert!(read_writer_lock(&root, WRITER_LOCK_FILE).is_some());
        super::take_stop_graces();
        let before = Instant::now();
        let deadline = service.stop(Duration::ZERO);
        let after = Instant::now();
        let graces = super::take_stop_graces();
        let held_at_return = service.shared.lock().holds.contains_key(&key);
        let writer_at_return = read_writer_lock(&root, WRITER_LOCK_FILE).is_some();
        drop(watcher);
        // LONG is only a hang guard while the real watcher and index finish teardown.
        let limit = Instant::now() + LONG;
        let mut state = service.shared.lock();
        while state.holds.contains_key(&key) || read_writer_lock(&root, WRITER_LOCK_FILE).is_some() {
            let left = limit.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "watcher teardown did not finish within LONG");
            state = service.shared.wait(state, left);
        }
        drop(state);
        assert!(deadline >= before + HOLD_TEARDOWN, "teardown receives its full bound");
        assert!(after >= deadline, "stop returns only after the blocked teardown's deadline");
        assert!(held_at_return, "the blocked teardown has not removed the hold");
        assert!(writer_at_return, "the blocked teardown has not released writer.pid");
        assert_eq!(graces.len(), 1, "only the effective stop is recorded");
        assert_eq!(graces[0].grace, Duration::ZERO);
        assert!(graces[0].teardown_wait <= HOLD_TEARDOWN, "the teardown wait is bounded");
    }

    #[test]
    fn stop_is_callable_through_a_shared_reference() {
        let service = BuilderService::start(recorded("service-stop-shared", LONG).options).unwrap();
        let shared: &BuilderService = &service;
        shared.stop(Duration::ZERO);
    }

    #[test]
    fn a_dropped_service_lets_its_roots_go() {
        let root = indexed_repo("service-drop-repo");
        let recorded = recorded("service-drop", LONG);
        // Native Drop is the behavior under test: the held roots are left for it to release.
        let service = BuilderService::start(recorded.options.clone()).unwrap();
        hold_root(&service.shared, &root);
        caught_up(&service.shared, &root.to_string_lossy());
        assert!(read_writer_lock(&root, WRITER_LOCK_FILE).is_some());
        // Stop only the runner loop, on its end event, so native zero-grace Drop joins rather than detaches it. Holds
        // and watchers remain for Drop to release. Residual limit: a runner stuck past 60 s fails this test's teardown
        // and can outlive its scratch tree.
        let deadline = Instant::now() + Duration::from_secs(60);
        let mut state = service.shared.lock();
        state.stopping = true;
        service.shared.notify();
        while !state.runner_done {
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "native-drop test runner did not end within 60 s");
            state = service.shared.wait(state, left);
        }
        drop(state);
        assert!(read_writer_lock(&root, WRITER_LOCK_FILE).is_some(), "native Drop still owns the release");
        let shared = service.shared.clone();
        drop(service);
        // LONG is only a hang guard while Drop's bounded teardown releases the root.
        let limit = Instant::now() + LONG;
        let mut state = shared.lock();
        while !state.holds.is_empty() || read_writer_lock(&root, WRITER_LOCK_FILE).is_some() {
            let left = limit.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "drop teardown did not finish within LONG");
            state = shared.wait(state, left);
        }
        drop(state);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
        drop(shared);
    }

    // Fork service.ts:195-206; fences.ts:173-182: whatever the teardown did, stop leaves no rebuild fence, and a
    // second stop releases nothing again.
    #[test]
    fn stop_releases_every_rebuild_fence() {
        let root = super::builder_test_support::repo("service-stop-fence-repo");
        let name = root.to_string_lossy().into_owned();
        let (service, _) = service("service-stop-fence");
        service.shared.lock().fences.fence(&name, super::FenceKind::Release, None).unwrap();
        assert!(read_writer_lock(&root, ::host_lock::writer::REBUILD_LOCK_FILE).is_some());
        service.stop(Duration::ZERO);
        assert!(!service.shared.lock().fences.is_fenced(&root));
        assert_eq!(read_writer_lock(&root, ::host_lock::writer::REBUILD_LOCK_FILE), None);
        service.stop(Duration::ZERO);
    }
}
