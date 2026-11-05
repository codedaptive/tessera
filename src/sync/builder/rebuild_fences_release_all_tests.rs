use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;
use crate::server::writer::{read_writer_lock, REBUILD_LOCK_FILE};
use crate::sync::JobKind;

// Fork fences.ts:173-182: stop releases every lease without awaiting tracked jobs.
#[test]
fn fence_release_all_does_not_wait_for_jobs() {
    let first = repo("fence-release-all-first");
    let second = repo("fence-release-all-second");
    let (shared, _) = idle_shared("fence-release-all");
    let mut state = shared.lock();
    for root in [&first, &second] {
        let name = root.to_string_lossy();
        state.fences.fence(&name, FenceKind::Index, None).unwrap();
        let id = state.queue.enqueue(JobKind::Sync, &name, &[]).unwrap();
        state.fences.require_live(&name).unwrap().track(&id);
    }
    state.queue.lease().unwrap();
    state.fences.release_all();
    assert!(state.fences.leases.is_empty());
    for root in [&first, &second] {
        assert!(read_writer_lock(root, REBUILD_LOCK_FILE).is_none());
    }
    assert!(state.queue.state().running.is_some());
    assert_eq!(state.queue.state().waiting.len(), 1);
}
