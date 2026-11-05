use super::queue_test_support::open_queue;
use super::JobKind;

// Fork queue.ts:132-142, 190-193.
#[test]
fn fence_queue_finds_own_and_also_roots_waiting_and_running() {
    let (dir, _, mut queue) = open_queue("fence-has-root");
    let other = dir.to_string_lossy().into_owned();
    let id = queue.enqueue_with_also_roots(JobKind::Seed, "/target", &[], &[other.clone()]).unwrap();
    assert!(queue.has_job_of("/target"));
    assert!(queue.has_job_of(&other));
    assert!(!queue.has_job_of("/unrelated"));
    assert!(queue.has_job(&id));
    assert_eq!(queue.lease().unwrap().id, id);
    assert!(queue.has_job_of("/target"));
    assert!(queue.has_job_of(&other));
    assert!(queue.has_job(&id));
    queue.complete(&id).unwrap();
    assert!(!queue.has_job_of("/target"));
    assert!(!queue.has_job_of(&other));
    assert!(!queue.has_job(&id));
}

// Fork queue.ts:132-142, 149-156.
#[test]
fn fence_queue_close_excludes_waiting_but_not_running_jobs() {
    let (_, _, mut queue) = open_queue("fence-close");
    let running = queue.enqueue(JobKind::Sync, "/running", &[]).unwrap();
    queue.lease().unwrap();
    let waiting = queue.enqueue(JobKind::Sync, "/waiting", &[]).unwrap();
    queue.close();
    assert!(queue.has_job_of("/running"));
    assert!(queue.has_job(&running));
    assert!(!queue.has_job_of("/waiting"));
    assert!(!queue.has_job(&waiting));
    queue.complete(&running).unwrap();
    assert!(!queue.has_job_of("/running"));
    assert!(!queue.has_job(&running));
}
