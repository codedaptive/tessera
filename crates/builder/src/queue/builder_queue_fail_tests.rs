use queuekit::QueueBackend;

use super::queue_test_support::open_queue;
use super::{BuilderQueueError, JobKind};
use ::watch_sync::WatchSyncError;

fn locked() -> WatchSyncError {
    WatchSyncError::LockUnavailable("codegraph.lock is held".into())
}

#[test]
fn a_contended_catch_up_is_retried_at_the_back_of_its_class_one_attempt_up() {
    let (_dir, clock, mut queue) = open_queue("fail-retry");
    let catch_up = queue.enqueue(JobKind::CatchUp, "/p", None, &[]).unwrap();
    queue.lease().unwrap();
    let open = queue.enqueue(JobKind::Open, "/q", None, &[]).unwrap();
    clock.set(3_000);
    let retry = queue.fail(&catch_up, &locked()).unwrap().expect("a retry");
    assert_ne!(retry, catch_up);
    let waiting = queue.state().waiting;
    assert_eq!(waiting.iter().map(|j| j.id.as_str()).collect::<Vec<_>>(), [open.as_str(), retry.as_str()]);
    assert_eq!((waiting[1].kind, waiting[1].attempt, waiting[1].not_before_ms), (JobKind::CatchUp, 1, 4_000));

    let finished: Vec<String> = queue.kit.backend().completed(None).unwrap().into_iter().map(|j| j.id.0).collect();
    assert_eq!(finished, [catch_up], "the failed job's row is finished");

    queue.lease().unwrap();
    queue.complete(&open).unwrap();
    clock.set(4_000);
    assert_eq!(queue.lease().unwrap().id, retry);
    let second = queue.fail(&retry, &locked()).unwrap().unwrap();
    let again = queue.state().waiting;
    assert_eq!((again[0].id.as_str(), again[0].attempt, again[0].not_before_ms), (second.as_str(), 2, 6_000));
}

#[test]
fn any_other_failure_is_final() {
    let (_dir, _clock, mut queue) = open_queue("fail-final");
    let catch_up = queue.enqueue(JobKind::CatchUp, "/p", None, &[]).unwrap();
    queue.lease().unwrap();
    assert_eq!(queue.fail(&catch_up, &WatchSyncError::Failed("corrupt".into())), Ok(None));
    let sync = queue.enqueue(JobKind::Sync, "/p", None, &[]).unwrap();
    queue.lease().unwrap();
    assert_eq!(queue.fail(&sync, &locked()), Ok(None), "only a catch-up is retried");
    assert!(queue.state().waiting.is_empty());
    assert!(queue.kit.backend().in_flight().unwrap().is_empty());
    assert_eq!(queue.fail(&sync, &locked()), Err(BuilderQueueError::NotRunning { id: sync }));
}

#[test]
fn a_closed_queue_does_not_write_a_retry() {
    let (_dir, _clock, mut queue) = open_queue("fail-after-close");
    let catch_up = queue.enqueue(JobKind::CatchUp, "/p", None, &[]).unwrap();
    assert_eq!(queue.lease().unwrap().id, catch_up);
    queue.close();
    assert_eq!(queue.fail(&catch_up, &locked()), Ok(None));
    assert!(queue.state().waiting.is_empty());
    assert!(queue.kit.backend().in_flight().unwrap().is_empty());
    let completed: Vec<String> = queue.kit.backend().completed(None).unwrap().into_iter().map(|job| job.id.0).collect();
    assert_eq!(completed, [catch_up], "only the original row is finished");
}

#[test]
fn a_root_cancelled_while_its_job_ran_is_not_retried() {
    let (_dir, _clock, mut queue) = open_queue("fail-cancelled");
    let catch_up = queue.enqueue(JobKind::CatchUp, "/p", None, &[]).unwrap();
    queue.lease().unwrap();
    queue.cancel("/p").unwrap();
    assert_eq!(queue.fail(&catch_up, &locked()), Ok(None));
    assert!(queue.state().waiting.is_empty());
}
