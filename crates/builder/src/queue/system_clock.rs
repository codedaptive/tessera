//! `SystemClock`: the queue clock on the machine's wall clock.

use std::time::{SystemTime, UNIX_EPOCH};

use super::QueueClock;

/// The wall clock. A time before the epoch reads as 0.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl QueueClock for SystemClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis() as u64)
    }
}
