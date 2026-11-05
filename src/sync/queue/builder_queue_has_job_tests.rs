use super::queue_test_support::open_queue;
use super::JobKind;

// Fork fences.ts:79-88: tracking asks about one job id, not all jobs of a root.
#[test]
fn fence_has_job_distinguishes_jobs_of_one_root() {
    let (_, _, mut queue) = open_queue("fence-has-job");
    let first = queue.enqueue(JobKind::WatchSync, "/r", &[]).unwrap();
    let second = queue.enqueue(JobKind::WatchSync, "/r", &[]).unwrap();
    queue.lease().unwrap();
    queue.complete(&first).unwrap();
    assert!(!queue.has_job(&first));
    assert!(queue.has_job(&second));
    assert!(!queue.has_job("unknown"));
}
