//! The wait between attempts on a held record lock (fork 4fdda779 project-registry.ts:157-163).

use std::time::Duration;

/// The longest pause: a long wait looks ten times a second.
const LONGEST_PAUSE: Duration = Duration::from_millis(100);

/// The pause after `pause`: doubled, capped at 100 ms, so a lock freed after a short hold is taken within
/// milliseconds.
pub fn next_pause(pause: Duration) -> Duration {
    (pause * 2).min(LONGEST_PAUSE)
}
