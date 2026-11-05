use super::builder_test_support::{idle_shared, repo};
use super::service_state::ServiceState;
use super::FenceKind;
use crate::sync::JobKind;

// Fork fences.ts:85-88; queue.ts:149-156: closed waiting jobs have settled in this builder.
#[test]
fn fence_idle_forgets_finished_and_closed_waiting_jobs() {
    let root = repo("fence-idle");
    let name = root.to_string_lossy();
    let (shared, _) = idle_shared("fence-idle");
    let mut state = shared.lock();
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    let id = state.queue.enqueue(JobKind::Sync, &name, &[]).unwrap();
    let ServiceState { fences, queue, .. } = &mut *state;
    let lease = fences.require_live(&name).unwrap();
    lease.track("already-finished");
    lease.track(&id);
    assert!(!lease.is_idle(queue));
    assert!(!lease.jobs.contains("already-finished"));
    queue.close();
    assert!(lease.is_idle(queue));
    assert!(lease.jobs.is_empty());
    fences.release_all();
}
