//! A hand-moved clock, a job builder and a queue in a temp state dir, for the queue's unit tests.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use super::{BuilderQueue, JobKind, QueueClock, QueuedJob};
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;

/// A clock the test sets.
pub(super) struct TestClock(AtomicU64);

impl TestClock {
    pub(super) fn at(ms: u64) -> Arc<TestClock> {
        Arc::new(TestClock(AtomicU64::new(ms)))
    }

    pub(super) fn set(&self, ms: u64) {
        self.0.store(ms, Ordering::SeqCst);
    }
}

impl QueueClock for TestClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// A fresh state dir and a queue opened on it, with its clock at 1000 ms.
pub(super) fn open_queue(name: &str) -> (TestDir, Arc<TestClock>, BuilderQueue) {
    let dir = temp_dir(&format!("queue-{name}"));
    let clock = TestClock::at(1_000);
    let queue = BuilderQueue::open(&dir, clock.clone()).unwrap();
    (dir, clock, queue)
}

/// A job as the pure helpers see one: `kind` on `root` in the default folder, attempt 0, ready at once.
pub(super) fn job(id: &str, kind: JobKind, root: &str) -> QueuedJob {
    QueuedJob {
        id: id.to_string(),
        kind,
        root: root.to_string(),
        folder: None,
        paths: Vec::new(),
        also_roots: Vec::new(),
        attempt: 0,
        not_before_ms: 0,
    }
}
