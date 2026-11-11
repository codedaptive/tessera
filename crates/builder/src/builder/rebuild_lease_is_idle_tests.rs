use super::builder_test_support::idle_shared;
use super::{FenceKind, RebuildLease};
use crate::JobKind;

fn lease() -> RebuildLease {
    RebuildLease {
        key: "/project".into(),
        root: "/project".into(),
        kind: FenceKind::Index,
        serial: 1,
        ending: false,
        released: false,
        holds_writer: false,
        jobs: Default::default(),
    }
}

// Fork fences.ts:79-88: idle once every tracked job has left the queue, waiting or running.
#[test]
fn fence_lease_is_idle_when_its_tracked_jobs_have_left_the_queue() {
    let (shared, _) = idle_shared("fence-lease-idle");
    let mut state = shared.lock();
    let mut lease = lease();
    assert!(lease.is_idle(&state.queue), "nothing tracked");
    let job = state.queue.enqueue(JobKind::Sync, "/project", &[]).unwrap();
    lease.track(&job);
    assert!(!lease.is_idle(&state.queue), "waiting");
    state.queue.lease().unwrap();
    assert!(!lease.is_idle(&state.queue), "running");
    state.queue.complete(&job).unwrap();
    assert!(lease.is_idle(&state.queue));
    assert!(lease.jobs.is_empty(), "a settled job is forgotten");
}

// Fork fences.ts:79-83: an id the queue does not hold counts as settled.
#[test]
fn fence_lease_forgets_an_id_the_queue_does_not_hold() {
    let (shared, _) = idle_shared("fence-lease-unknown");
    let state = shared.lock();
    let mut lease = lease();
    lease.track("0123456789abcdef0123456789abcdef");
    assert!(lease.is_idle(&state.queue));
}
