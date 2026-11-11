use super::queue_test_support::open_queue;
use super::JobKind;

// Fork queue.ts:132-142: a job names a root as its own or as one of its also_roots, waiting or running.
#[test]
fn fence_queue_has_job_of_its_root_and_also_roots() {
    let (_dir, _clock, mut queue) = open_queue("fence-has-job-of");
    let id = queue.enqueue_with_also_roots(JobKind::Seed, "/target", &[], &["/source".into()]).unwrap();
    for (root, named) in [("/target", true), ("/source", true), ("/unrelated", false)] {
        assert_eq!(queue.has_job_of(root), named, "waiting, {root}");
    }
    queue.lease().unwrap();
    for (root, named) in [("/target", true), ("/source", true), ("/unrelated", false)] {
        assert_eq!(queue.has_job_of(root), named, "running, {root}");
    }
    queue.complete(&id).unwrap();
    assert!(!queue.has_job_of("/target"));
    assert!(!queue.has_job_of("/source"));
}

// Fork queue.ts:132-142, 149-156: a closed queue's waiting jobs do not count; its running job does.
#[test]
fn fence_queue_has_job_of_ignores_waiting_jobs_once_closed() {
    let (_dir, _clock, mut queue) = open_queue("fence-has-job-of-closed");
    queue.enqueue(JobKind::Sync, "/running", &[]).unwrap();
    queue.lease().unwrap();
    queue.enqueue_with_also_roots(JobKind::Sync, "/waiting", &[], &["/read".into()]).unwrap();
    queue.close();
    assert!(queue.has_job_of("/running"));
    assert!(!queue.has_job_of("/waiting"));
    assert!(!queue.has_job_of("/read"));
}
