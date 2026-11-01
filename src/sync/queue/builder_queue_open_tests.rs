use queuekit::QueueBackend;

use super::queue_test_support::{open_queue, TestClock};
use super::{BuilderQueue, BuilderQueueError, JobKind, QueueClock, BUILDER_QUEUE_FILENAME};

#[test]
fn opens_the_queue_file_in_the_state_dir_with_the_lease_beside_it() {
    let (dir, _clock, queue) = open_queue("open-files");
    assert!(dir.join(BUILDER_QUEUE_FILENAME).is_file());
    assert!(dir.join("tessera-builder.drain.lease").is_file());
    assert_eq!(queue.state().running, None);
    assert!(queue.state().waiting.is_empty());
    drop(queue);
    assert!(!dir.join("tessera-builder.drain.lease").exists(), "dropping the queue lets the lease go");
}

#[test]
fn a_second_builder_is_refused_while_the_first_holds_the_queue() {
    let (dir, clock, first) = open_queue("open-busy");
    let refused = BuilderQueue::open(&dir, clock.clone()).err();
    assert_eq!(refused, Some(BuilderQueueError::Busy { path: dir.join(BUILDER_QUEUE_FILENAME) }));
    drop(first);
    BuilderQueue::open(&dir, clock).unwrap();
}

#[test]
fn reopening_puts_back_the_jobs_a_builder_left_claimed_and_drops_finished_ones() {
    let (dir, clock, mut first) = open_queue("open-reclaim");
    let done = first.enqueue(JobKind::Sync, "/done", &[]).unwrap();
    let running = first.enqueue(JobKind::ColdBuild, "/running", &[]).unwrap();
    let waiting = first.enqueue(JobKind::ColdBuild, "/waiting", &[]).unwrap();
    assert_eq!(first.lease().unwrap().id, done);
    first.complete(&done).unwrap();
    assert_eq!(first.lease().unwrap().id, running);
    drop(first);

    let second = BuilderQueue::open(&dir, TestClock::at(clock.now_ms())).unwrap();
    let ids: Vec<String> = second.state().waiting.into_iter().map(|job| job.id).collect();
    assert_eq!(ids, [running, waiting], "both wait again, in the order written");
    assert!(second.kit.backend().completed(None).unwrap().is_empty(), "the finished row was pruned");
}
