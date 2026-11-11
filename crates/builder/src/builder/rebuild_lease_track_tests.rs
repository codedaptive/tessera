use super::builder_test_support::idle_shared;
use super::rebuild_lease_test_support::lease;
use crate::JobKind;

// Fork fences.ts:79-83: a tracked job keeps the lease busy while the queue holds it.
#[test]
fn fence_lease_track_keeps_the_lease_busy_while_the_queue_holds_the_job() {
    let (shared, _) = idle_shared("fence-lease-track");
    let mut state = shared.lock();
    let mut lease = lease();
    let job = state.queue.enqueue(JobKind::Sync, "/project", &[]).unwrap();
    lease.track(&job);
    assert!(lease.jobs.contains(&job));
    assert!(!lease.is_idle(&state.queue));
}
