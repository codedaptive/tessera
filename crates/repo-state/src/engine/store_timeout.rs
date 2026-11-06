//! Store a measurement bound in nanoseconds, saturating at `u64::MAX`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub(super) fn store_timeout(cell: &AtomicU64, timeout: Duration) {
    cell.store(u64::try_from(timeout.as_nanos()).unwrap_or(u64::MAX), Ordering::Relaxed);
}
