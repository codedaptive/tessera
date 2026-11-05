use queuekit::QueueBackend;

use super::queue_test_support::open_queue;
use super::{JobKind, QueuedJob};

#[test]
fn queues_a_job_with_its_paths_in_the_file() {
    let (_dir, _clock, mut queue) = open_queue("enqueue");
    let paths = vec!["src/a.rs".to_string(), "src/b.rs".to_string()];
    let id = queue.enqueue(JobKind::WatchSync, "/r", &paths).unwrap();
    let expected = QueuedJob {
        id: id.clone(),
        kind: JobKind::WatchSync,
        root: "/r".into(),
        paths,
        also_roots: vec![],
        attempt: 0,
        not_before_ms: 0,
    };
    assert_eq!(queue.state().waiting, [expected]);
    assert_eq!(queue.kit.backend().in_flight().unwrap()[0].id.0, id);
}

#[test]
fn a_sync_of_a_root_with_one_waiting_shares_it_but_not_a_running_one() {
    let (_dir, _clock, mut queue) = open_queue("enqueue-coalesce");
    queue.enqueue(JobKind::ColdBuild, "/cold", &[]).unwrap();
    queue.lease().unwrap();
    let first = queue.enqueue(JobKind::Sync, "/z", &[]).unwrap();
    assert_eq!(queue.enqueue(JobKind::Sync, "/z", &[]).unwrap(), first, "shared while it waits");
    assert_eq!(queue.kit.backend().in_flight().unwrap().len(), 2, "no second row written");
    assert_ne!(queue.enqueue(JobKind::Sync, "/y", &[]).unwrap(), first, "another root");

    let cold = queue.state().running.unwrap().id;
    queue.complete(&cold).unwrap();
    assert_eq!(queue.lease().unwrap().id, first);
    let after = queue.enqueue(JobKind::Sync, "/z", &[]).unwrap();
    assert_ne!(after, first, "a sync asked for while one runs is its own job");
}

#[test]
fn closed_queue_refuses_enqueue_without_writing_a_row() {
    let (_dir, _clock, mut queue) = open_queue("enqueue-after-close");
    let before = queue.kit.backend().in_flight().unwrap().len();
    queue.close();
    let error = queue.enqueue(JobKind::ColdBuild, "/new", &[]).unwrap_err();
    assert_eq!(error.to_string(), "the index builder is stopping");
    assert_eq!(queue.kit.backend().in_flight().unwrap().len(), before, "no new queue row");
    assert!(queue.state().waiting.is_empty());
}

#[test]
fn two_watch_syncs_of_one_root_stay_two_jobs() {
    let (_dir, _clock, mut queue) = open_queue("enqueue-watch");
    let a = queue.enqueue(JobKind::WatchSync, "/r", &["a.rs".to_string()]).unwrap();
    let b = queue.enqueue(JobKind::WatchSync, "/r", &["b.rs".to_string()]).unwrap();
    assert_ne!(a, b);
    assert_eq!(queue.state().waiting.len(), 2);
}
