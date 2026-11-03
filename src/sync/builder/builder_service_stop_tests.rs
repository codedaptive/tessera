use std::time::{Duration, Instant};

use super::builder_test_support::{indexed_repo, recorded, service, LIMIT};
use super::BuilderService;
use super::caught_up::caught_up;
use super::hold_root::hold_root;
use super::sync_root::sync_root;
use crate::server::writer::{read_writer_lock, WRITER_LOCK_FILE};
use crate::sync::WatchSyncError;

#[test]
fn stop_releases_every_hold_and_refuses_what_comes_after() {
    let root = indexed_repo("service-stop-repo");
    let (mut service, _) = service("service-stop");
    let key = root.to_string_lossy().into_owned();
    hold_root(&service.shared, &root);
    caught_up(&service.shared, &key);
    service.stop(Duration::from_secs(5));
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
    assert!(service.shared.lock().holds.is_empty());
    assert!(service.threads.is_empty(), "both threads joined");
    assert_eq!(sync_root(&service.shared, &key), Err(WatchSyncError::Failed(format!("{key} is not held by the index builder"))));
    service.stop(Duration::ZERO);
}

#[test]
fn a_dropped_service_lets_its_roots_go() {
    let root = indexed_repo("service-drop-repo");
    let recorded = recorded("service-drop", LIMIT);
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
    drop(service);
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
}
