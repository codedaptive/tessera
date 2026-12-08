use queuekit::QueueBackend;

use super::queue_test_support::open_queue;
use super::JobKind;

#[test]
fn drops_a_roots_waiting_jobs_and_leaves_its_running_one_and_other_roots() {
    let (_dir, _clock, mut queue) = open_queue("cancel");
    let running = queue.enqueue(JobKind::Open, "/p", None, &[]).unwrap();
    queue.lease().unwrap();
    let a = queue.enqueue(JobKind::CatchUp, "/p", None, &[]).unwrap();
    let other = queue.enqueue(JobKind::Sync, "/q", None, &[]).unwrap();
    let b = queue.enqueue(JobKind::ColdBuild, "/p", None, &[]).unwrap();

    assert_eq!(queue.cancel("/p").unwrap(), 2);
    let state = queue.state();
    assert_eq!(state.running.map(|j| j.id), Some(running.clone()), "a running job is never interrupted");
    assert_eq!(state.waiting.into_iter().map(|j| j.id).collect::<Vec<_>>(), [other]);
    let mut finished: Vec<String> = queue.kit.backend().completed(None).unwrap().into_iter().map(|j| j.id.0).collect();
    finished.sort();
    let mut expected = vec![a, b];
    expected.sort();
    assert_eq!(finished, expected);
    assert!(queue.running_cancelled);
    assert_eq!(queue.cancel("/none").unwrap(), 0);
    queue.complete(&running).unwrap();
}
