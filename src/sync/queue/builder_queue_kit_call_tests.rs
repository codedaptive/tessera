use queuekit::{PersistenceKitBackend, QueueError, QueueKit};

use super::connect_queue_file::connect_queue_file;
use super::queue_test_support::open_queue;
use super::{BuilderQueueError, JobKind, BUILDER_QUEUE_FILENAME};

#[test]
fn a_failed_call_replaces_a_connection_left_inside_a_transaction() {
    let (dir, _clock, mut queue) = open_queue("kit-call");
    let path = dir.join(BUILDER_QUEUE_FILENAME);
    // The state PersistenceKit leaves after a failed COMMIT: a transaction open on the queue's connection.
    let stuck = connect_queue_file(&path).unwrap();
    queue.kit = QueueKit::new(PersistenceKitBackend::new(stuck.clone()));
    stuck.row_store().begin_transaction().unwrap();
    drop(stuck);

    let err = queue.kit_call(|_| Err::<(), _>(QueueError::WriteFailed("commit".into()))).unwrap_err();
    assert_eq!(err, BuilderQueueError::Kit("WriteFailed(\"commit\")".into()));

    // The stuck connection is closed, so its transaction and the write lock are gone.
    let other = connect_queue_file(&path).unwrap();
    other.row_store().begin_transaction().unwrap();
    other.row_store().commit_transaction().unwrap();
    drop(other);
    let id = queue.enqueue(JobKind::Sync, "/r", &[]).unwrap();
    assert_eq!(queue.lease().map(|job| job.id), Some(id));
}

#[test]
fn a_call_that_succeeds_returns_its_value() {
    let (_dir, _clock, mut queue) = open_queue("kit-call-ok");
    assert_eq!(queue.kit_call(|_| Ok::<_, QueueError>(7)), Ok(7));
}
