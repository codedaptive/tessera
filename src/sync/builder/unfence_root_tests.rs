use std::path::Path;
use std::sync::{mpsc, Mutex};
use std::time::Instant;

use super::builder_test_support::{idle_shared, repo, LONG};
use super::unfence_root::unfence_root;
use super::FenceKind;
use crate::server::writer::{read_writer_lock, release_writer_lock, try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use crate::sync::JobKind;

static RELEASES: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn recording_release(root: &Path, file: &str) {
    RELEASES.lock().unwrap().push(file.into());
    release_writer_lock(root, file);
}

// Fork fences.ts:79-88, 155-171, 184-210.
#[test]
fn fence_unfence_waits_for_queued_and_running_jobs_then_releases_writer_first() {
    let root = repo("fence-unfence");
    let key = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-unfence");
    RELEASES.lock().unwrap().clear();
    let first = {
        let mut state = shared.lock();
        state.fences.release = recording_release;
        state.fences.fence(&key, FenceKind::Index, None).unwrap();
        assert!(matches!(try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap(), WriterAcquire::Acquired { .. }));
        let first = state.queue.enqueue(JobKind::Sync, &key, &[]).unwrap();
        state.queue.lease().unwrap();
        let lease = state.fences.require_live(&key).unwrap();
        lease.note_writer();
        assert!(lease.writer());
        lease.track(&first);
        first
    };
    let (finished, done) = mpsc::channel();
    let worker = {
        let (shared, key) = (shared.clone(), key.clone());
        std::thread::spawn(move || {
            unfence_root(&shared, &key);
            finished.send(()).unwrap();
        })
    };
    let deadline = Instant::now() + LONG;
    let mut state = shared.lock();
    while state.fences.require_live(&key).is_ok() {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "unfence never marked the lease ending");
        state = shared.wait(state, left);
    }
    assert!(!worker.is_finished());
    assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_some());
    assert!(read_writer_lock(&root, WRITER_LOCK_FILE).is_some());
    state.queue.complete(&first).unwrap();
    let second = state.queue.enqueue(JobKind::Sync, &key, &[]).unwrap();
    state.fences.leases.get_mut(&key).unwrap().track(&second);
    drop(state);
    shared.notify();
    let mut state = shared.lock();
    assert!(!worker.is_finished());
    assert!(state.fences.is_fenced(&root));
    assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_some());
    assert_eq!(state.queue.lease().unwrap().id, second);
    state.queue.complete(&second).unwrap();
    drop(state);
    shared.notify();
    done.recv_timeout(LONG).unwrap();
    worker.join().unwrap();
    assert!(!shared.lock().fences.is_fenced(&root));
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    assert_eq!(*RELEASES.lock().unwrap(), [WRITER_LOCK_FILE, REBUILD_LOCK_FILE]);
}

// Fork fences.ts:161-163.
#[test]
fn fence_unfence_without_a_lease_returns() {
    let (shared, _) = idle_shared("fence-no-lease");
    let (finished, done) = mpsc::channel();
    let worker = {
        let shared = shared.clone();
        std::thread::spawn(move || {
            unfence_root(&shared, "/no-such-lease");
            finished.send(()).unwrap();
        })
    };
    done.recv_timeout(LONG).unwrap();
    worker.join().unwrap();
    assert!(!shared.lock().fences.is_fenced(Path::new("/no-such-lease")));
}

// Fork fences.ts:161-171, 195-209.
#[test]
fn fence_old_unfence_cannot_release_a_new_lease() {
    let root = repo("fence-new-lease");
    let key = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-new-lease");
    {
        let mut state = shared.lock();
        state.fences.fence(&key, FenceKind::Index, None).unwrap();
        let job = state.queue.enqueue(JobKind::Sync, &key, &[]).unwrap();
        state.fences.require_live(&key).unwrap().track(&job);
    }
    let (finished, done) = mpsc::channel();
    let worker = {
        let (shared, key) = (shared.clone(), key.clone());
        std::thread::spawn(move || {
            unfence_root(&shared, &key);
            finished.send(()).unwrap();
        })
    };
    let deadline = Instant::now() + LONG;
    let mut state = shared.lock();
    while state.fences.require_live(&key).is_ok() {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "unfence never marked the lease ending");
        state = shared.wait(state, left);
    }
    state.fences.release_all();
    state.fences.fence(&key, FenceKind::Release, None).unwrap();
    drop(state);
    shared.notify();
    done.recv_timeout(LONG).unwrap();
    worker.join().unwrap();
    let mut state = shared.lock();
    assert!(state.fences.is_removing(&root));
    assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_some());
    state.fences.release_all();
}
