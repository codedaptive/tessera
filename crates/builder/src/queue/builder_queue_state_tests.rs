use super::queue_test_support::open_queue;
use super::{JobKind, QueueState, MAINTENANCE_ROOT};

#[test]
fn lists_the_running_job_and_the_waiting_ones_in_lease_order() {
    let (_dir, _clock, mut queue) = open_queue("state");
    assert_eq!(queue.state(), QueueState::default());
    let x = queue.enqueue(JobKind::ColdBuild, "/x", &[]).unwrap();
    queue.lease().unwrap();
    let y = queue.enqueue(JobKind::ColdBuild, "/y", &[]).unwrap();
    let z = queue.enqueue(JobKind::WatchSync, "/z", &["a.rs".to_string()]).unwrap();
    let w = queue.enqueue(JobKind::Seed, "/w", &[]).unwrap();
    let state = queue.state();
    assert_eq!(state.running.map(|j| (j.id, j.kind)), Some((x, JobKind::ColdBuild)));
    let waiting: Vec<String> = state.waiting.into_iter().map(|j| j.id).collect();
    assert_eq!(waiting, [z, w, y]);
}

#[test]
fn lists_waiting_maintenance_jobs_after_the_sync_and_cold_classes() {
    let (_dir, _clock, mut queue) = open_queue("state-maintenance");
    let m1 = queue.enqueue(JobKind::MaintainCleanUp, MAINTENANCE_ROOT, &[]).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, "/c", &[]).unwrap();
    let m2 = queue.enqueue(JobKind::MaintainTruncateWal, "/held", &[]).unwrap();
    let sync = queue.enqueue(JobKind::Sync, "/s", &[]).unwrap();
    let waiting: Vec<String> = queue.state().waiting.into_iter().map(|j| j.id).collect();
    assert_eq!(waiting, [sync, cold, m1, m2]);
}
