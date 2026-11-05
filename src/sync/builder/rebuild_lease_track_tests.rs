use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:79-83: tracking records the queue job's identity.
#[test]
fn fence_tracking_the_same_job_keeps_one_identity() {
    let root = repo("fence-track");
    let name = root.to_string_lossy();
    let (shared, _) = idle_shared("fence-track");
    let mut state = shared.lock();
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    let lease = state.fences.require_live(&name).unwrap();
    lease.track("job");
    lease.track("job");
    assert_eq!(lease.jobs.len(), 1);
    assert!(lease.jobs.contains("job"));
    state.fences.release_all();
}
