//! `window_busy_pause`: how long the bulk index window waits after a BUSY failure, and when it gives up.

use std::time::Duration;

/// How many BUSY failures the window waits out before it gives up. The lock it meets on a writer with no busy
/// handler is held briefly, by a reader re-reading the WAL index header; five doubling waits (31 ms of waiting in
/// all) are chosen to outlast a brief hold while keeping the waits well under a second.
const WINDOW_BUSY_RETRIES: u32 = 5;

/// The wait after the window's `failures`-th BUSY failure: 2^(failures-1) ms for 1 to `WINDOW_BUSY_RETRIES`
/// (1, 2, 4, 8, 16 ms), and None for 0 or past the bound, where the call gives up.
pub(in crate::database) fn window_busy_pause(failures: u32) -> Option<Duration> {
    (1..=WINDOW_BUSY_RETRIES)
        .contains(&failures)
        .then(|| Duration::from_millis(1 << (failures - 1)))
}
