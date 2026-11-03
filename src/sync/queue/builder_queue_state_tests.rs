use super::queue_test_support::open_queue;
use super::{JobKind, QueueState};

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
