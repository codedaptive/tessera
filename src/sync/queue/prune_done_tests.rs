use queuekit::{ObservationStatus, QueueBackend, HLC};

use super::builder_stream::builder_stream;
use super::kit_job::kit_job;
use super::open_kit::open_kit;
use super::prune_done::prune_done;
use super::queue_test_support::job;
use super::JobKind;
use crate::sync::git::fake_git::temp_dir;

#[test]
fn drops_finished_rows_and_keeps_waiting_and_claimed_ones() {
    let dir = temp_dir("queue-prune");
    let (kit, storage) = open_kit(&dir.join("q.db")).unwrap();
    let backend = kit.backend();
    let stamp = |n| HLC { physical_time: n, logical_count: 0, node_id: 1 };
    backend.write(&kit_job(&job("done1", JobKind::Sync, "/a"), stamp(1)).unwrap()).unwrap();
    backend.write(&kit_job(&job("done2", JobKind::Sync, "/b"), stamp(2)).unwrap()).unwrap();
    backend.write(&kit_job(&job("claimed", JobKind::Sync, "/c"), stamp(3)).unwrap()).unwrap();
    backend.drain_available_for_stream(&builder_stream()).unwrap();
    backend.complete(&queuekit::JobId("done1".into()), ObservationStatus::Done, Vec::new()).unwrap();
    backend.complete(&queuekit::JobId("done2".into()), ObservationStatus::Blocked, Vec::new()).unwrap();
    backend.write(&kit_job(&job("waiting", JobKind::Sync, "/d"), stamp(4)).unwrap()).unwrap();

    assert_eq!(prune_done(storage.as_ref()).unwrap(), 2);
    assert!(backend.completed(Some(&builder_stream())).unwrap().is_empty());
    let in_flight: Vec<String> = backend.in_flight().unwrap().into_iter().map(|j| j.id.0).collect();
    assert_eq!(in_flight, ["claimed"]);
    assert_eq!(backend.pending_count_for_stream(&builder_stream()).unwrap(), 1);
    assert_eq!(prune_done(storage.as_ref()).unwrap(), 0, "nothing left to drop");
}
