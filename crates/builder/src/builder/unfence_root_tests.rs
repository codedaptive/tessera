use std::path::Path;
use std::sync::{mpsc, Arc};

use super::builder_test_support::{idle_shared, repo, LONG};
use super::service_shared::ServiceShared;
use super::unfence_root::unfence_root;
use super::FenceKind;
use crate::JobKind;
use ::host_lock::writer::{read_writer_lock, REBUILD_LOCK_FILE};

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

mod integration {
    use super::*;

    // Unfence releases the root's rebuild.pid at once and leaves its jobs to the queue; the fork (fences.ts:155-192)
    // waits for the lease's jobs first.
    #[test]
    fn rit_fence_unfence_releases_the_lease_and_leaves_its_jobs() {
        let root = repo("fence-unfence-releases");
        let key = root.to_string_lossy().into_owned();
        let (shared, _) = idle_shared("fence-unfence-releases");
        {
            let mut state = shared.lock();
            state.fences.fence(&key, FenceKind::Index, None).unwrap();
            state.queue.enqueue(JobKind::Sync, &key, &[]).unwrap();
        }
        unfence_root(&shared, &key);
        let state = shared.lock();
        assert!(!state.fences.is_fenced(&root));
        assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
        assert_eq!(state.queue.state().waiting.len(), 1, "the root's job is not preempted");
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
}
