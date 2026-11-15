use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use super::builder_test_support::{idle_shared, repo, LONG};
use super::service_shared::ServiceShared;
use super::unfence_root::unfence_root;
use super::FenceKind;
use crate::JobKind;
use ::host_lock::writer::{
    read_writer_lock, release_writer_lock, try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE,
};

/// How long an unfence that must still be waiting is given to return wrongly. A correct unfence cannot fail this
/// wait; a busy machine can only make it miss an early return, never fail a right one.
const STILL_WAITING: Duration = Duration::from_millis(200);

/// Every release through the seam, as (root, lock file), across the tests of this file.
static RELEASES: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn recording_release(root: &Path, file: &str) {
    RELEASES.lock().unwrap().push((root.to_string_lossy().into_owned(), file.to_string()));
    release_writer_lock(root, file);
}

fn releases_of(root: &str) -> Vec<String> {
    RELEASES.lock().unwrap().iter().filter(|(of, _)| of == root).map(|(_, file)| file.clone()).collect()
}

/// Runs `unfence_root` on its own thread; the receiver gets one message when it returns.
fn unfence_on_thread(shared: &Arc<ServiceShared>, root: &str) -> (mpsc::Receiver<()>, std::thread::JoinHandle<()>) {
    let (finished, done) = mpsc::channel();
    let (shared, root) = (shared.clone(), root.to_string());
    let worker = std::thread::spawn(move || {
        unfence_root(&shared, &root);
        finished.send(()).unwrap();
    });
    (done, worker)
}

/// Waits on the service's changes until the lease of `root` is no longer live (unfence marked it ending).
fn wait_until_ending(shared: &ServiceShared, root: &str) {
    let deadline = Instant::now() + LONG;
    let mut state = shared.lock();
    while state.fences.require_live(root).is_ok() {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "hang guard: unfence never marked the lease ending");
        state = shared.wait(state, left);
    }
}

// Fork fences.ts:194-205: a lease that took writer.pid releases it before rebuild.pid.
#[test]
fn rit_fence_unfence_releases_writer_before_rebuild() {
    let root = repo("fence-unfence-order");
    let key = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-unfence-order");
    {
        let mut state = shared.lock();
        state.fences.release = recording_release;
        state.fences.fence(&key, FenceKind::Index, None).unwrap();
        let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
        assert!(matches!(taken, WriterAcquire::Acquired { .. }));
        state.fences.require_live(&key).unwrap().note_writer();
    }
    unfence_root(&shared, &key);
    assert_eq!(releases_of(&key), ["writer.pid", "rebuild.pid"]);
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
}

mod integration {
    use super::*;

    // Fork fences.ts:155-171, 184-192: unfence marks the lease ending at once and waits for its tracked job.
    #[test]
    fn rit_fence_unfence_waits_for_the_tracked_job_then_releases() {
        let root = repo("fence-unfence-waits");
        let key = root.to_string_lossy().into_owned();
        let (shared, _) = idle_shared("fence-unfence-waits");
        let job = {
            let mut state = shared.lock();
            state.fences.fence(&key, FenceKind::Index, None).unwrap();
            let job = state.queue.enqueue(JobKind::Sync, &key, &[]).unwrap();
            state.queue.lease().unwrap();
            state.fences.require_live(&key).unwrap().track(&job);
            job
        };
        let (done, worker) = unfence_on_thread(&shared, &key);
        wait_until_ending(&shared, &key);
        // Waited with the lock free, so an unfence that returns while the job runs is seen here; a waiting one passes.
        assert_eq!(done.recv_timeout(STILL_WAITING), Err(mpsc::RecvTimeoutError::Timeout), "unfence returned under a running job");
        {
            let mut state = shared.lock();
            assert!(state.fences.is_fenced(&root));
            assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().pid, std::process::id());
            state.queue.complete(&job).unwrap();
        }
        shared.notify();
        done.recv_timeout(LONG).unwrap();
        worker.join().unwrap();
        assert!(!shared.lock().fences.is_fenced(&root));
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    }

    // Fork fences.ts:161-163: a root with no lease returns at once.
    #[test]
    fn fence_unfence_without_a_lease_returns_at_once() {
        let (shared, _) = idle_shared("fence-unfence-none");
        shared.lock().queue.enqueue(JobKind::Sync, "/no-lease", &[]).unwrap();
        let (done, worker) = unfence_on_thread(&shared, "/no-lease");
        done.recv_timeout(LONG).unwrap();
        worker.join().unwrap();
        assert!(!shared.lock().fences.is_fenced(Path::new("/no-lease")));
    }

    // Fork fences.ts:195-196, 208: an older unfence never releases a newer lease of the same root.
    #[test]
    fn rit_fence_older_unfence_leaves_a_newer_lease() {
        let root = repo("fence-unfence-newer");
        let key = root.to_string_lossy().into_owned();
        let (shared, _) = idle_shared("fence-unfence-newer");
        {
            let mut state = shared.lock();
            state.fences.fence(&key, FenceKind::Index, None).unwrap();
            let job = state.queue.enqueue(JobKind::Sync, &key, &[]).unwrap();
            state.fences.require_live(&key).unwrap().track(&job);
        }
        let (done, worker) = unfence_on_thread(&shared, &key);
        wait_until_ending(&shared, &key);
        {
            let mut state = shared.lock();
            state.fences.release_all();
            state.fences.fence(&key, FenceKind::Release, None).unwrap();
        }
        shared.notify();
        done.recv_timeout(LONG).unwrap();
        worker.join().unwrap();
        let mut state = shared.lock();
        assert!(state.fences.is_removing(&root), "the newer release lease is kept");
        assert_eq!(state.fences.require_live(&key).map(|lease| lease.ending), Ok(false));
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().pid, std::process::id());
        state.fences.release_all();
    }
}
