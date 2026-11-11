use super::queue_test_support::open_queue;
use super::JobKind;

// Fork fences.ts:79-88: a job is held while it waits or runs, and not once it is finished.
#[test]
fn fence_queue_has_a_job_while_it_waits_or_runs() {
    let (_dir, _clock, mut queue) = open_queue("fence-has-job");
    let id = queue.enqueue(JobKind::Sync, "/r", &[]).unwrap();
    assert!(queue.has_job(&id), "waiting");
    assert!(!queue.has_job("0123456789abcdef0123456789abcdef"));
    queue.lease().unwrap();
    assert!(queue.has_job(&id), "running");
    queue.complete(&id).unwrap();
    assert!(!queue.has_job(&id), "finished");
}

// Fork queue.ts:149-156: after close a waiting job no longer runs in this builder; the running one still does.
#[test]
fn fence_queue_close_drops_waiting_jobs_from_has_job() {
    let (_dir, _clock, mut queue) = open_queue("fence-has-job-closed");
    let running = queue.enqueue(JobKind::Sync, "/running", &[]).unwrap();
    queue.lease().unwrap();
    let waiting = queue.enqueue(JobKind::Sync, "/waiting", &[]).unwrap();
    queue.close();
    assert!(queue.has_job(&running));
    assert!(!queue.has_job(&waiting));
}
