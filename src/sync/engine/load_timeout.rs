//! Load a measurement bound stored in nanoseconds.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

// The bound is an independent scalar; it does not publish or synchronize any other state.
pub(super) fn load_timeout(cell: &AtomicU64) -> Duration {
    Duration::from_nanos(cell.load(Ordering::Relaxed))
}
