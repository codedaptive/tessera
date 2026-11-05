use std::sync::mpsc;

use super::builder_test_support::{idle_shared, repo, LONG};
use super::drain_root::drain_root;
use crate::sync::JobKind;

// Fork queue.ts:132-142, 190-193; service.ts:125-126.
#[test]
fn fence_drain_waits_for_own_job_and_also_root_job() {
    let root = repo("fence-drain-root");
    let key = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-drain");
    let (own, source) = {
        let mut state = shared.lock();
        let own = state.queue.enqueue(JobKind::Sync, &key, &[]).unwrap();
        state.queue.lease().unwrap();
        let source = state.queue.enqueue_with_also_roots(JobKind::Seed, "/other", &[], &[key.clone()]).unwrap();
        (own, source)
    };
    let (entered, ready) = mpsc::channel();
    let (finished, done) = mpsc::channel();
    let worker = {
        let (shared, key) = (shared.clone(), key.clone());
        std::thread::spawn(move || {
            entered.send(()).unwrap();
            drain_root(&shared, &key);
            finished.send(()).unwrap();
        })
    };
    ready.recv_timeout(LONG).unwrap();
    let mut state = shared.lock();
    assert!(state.queue.has_job_of(&key));
    assert!(!worker.is_finished());
    state.queue.complete(&own).unwrap();
    assert_eq!(state.queue.lease().unwrap().id, source);
    assert!(state.queue.has_job_of(&key));
    drop(state);
    shared.notify();
    let mut state = shared.lock();
    assert!(!worker.is_finished());
    assert!(matches!(done.try_recv(), Err(mpsc::TryRecvError::Empty)));
    assert!(state.queue.has_job_of(&key));
    state.queue.complete(&source).unwrap();
    drop(state);
    shared.notify();
    done.recv_timeout(LONG).unwrap();
    worker.join().unwrap();
}

// Fork queue.ts:132-142, 149-156.
#[test]
fn fence_drain_returns_for_unrelated_root_and_closed_waiting_jobs() {
    let (shared, _) = idle_shared("fence-drain-closed");
    shared.lock().queue.enqueue(JobKind::Sync, "/waiting", &[]).unwrap();
    let (finished, done) = mpsc::channel();
    let (proceed, closed) = mpsc::channel();
    let worker = {
        let shared = shared.clone();
        std::thread::spawn(move || {
            drain_root(&shared, "/other");
            finished.send(()).unwrap();
            closed.recv_timeout(LONG).unwrap();
            drain_root(&shared, "/waiting");
            finished.send(()).unwrap();
        })
    };
    done.recv_timeout(LONG).unwrap();
    shared.lock().queue.close();
    proceed.send(()).unwrap();
    done.recv_timeout(LONG).unwrap();
    worker.join().unwrap();
    assert!(!shared.lock().queue.has_job_of("/waiting"));
}
