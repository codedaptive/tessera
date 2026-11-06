//! The test-only observation facility for `BuilderService::stop` (S-34): the effective stop writes its grace and
//! teardown wait here, and a test reads them back, so the bounds are observed instead of timed under load (the
//! pattern of `open_index_writer.rs`). One facility: a writer and its reader.
#![cfg(any(test, feature = "test-support"))]

use std::cell::RefCell;
use std::time::Duration;

use super::StopGrace;

thread_local! {
    static STOP_GRACES: RefCell<Vec<StopGrace>> = const { RefCell::new(Vec::new()) };
}

/// Records, on this thread, what an effective stop gave: `grace` and the `teardown_wait` it passed on.
pub(super) fn record_stop_grace(grace: Duration, teardown_wait: Duration) {
    STOP_GRACES.with(|graces| graces.borrow_mut().push(StopGrace { grace, teardown_wait }));
}

/// Takes this thread's recorded stops in the order they were made, clearing them for the next observation.
pub(crate) fn take_stop_graces() -> Vec<StopGrace> {
    STOP_GRACES.with(|graces| std::mem::take(&mut *graces.borrow_mut()))
}
