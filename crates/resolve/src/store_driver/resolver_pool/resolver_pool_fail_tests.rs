use super::{PoolFailed, ResolverPool};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::mpsc;

#[test]
fn zut_fail_gives_the_reason_and_marks_the_pool_failed() {
    let pool = ResolverPool {
        inboxes: Vec::new(), outbox: mpsc::channel().1, handles: Vec::new(), failed: Cell::new(false),
        next_batch: Cell::new(0), in_flight: RefCell::new(Vec::new()), open: RefCell::new(VecDeque::new()),
    };
    assert_eq!(pool.fail("x".into()), PoolFailed { reason: "x".into() });
    assert!(pool.failed.get());
}
