//! `SystemClock::new`: a system clock starting now.

use std::time::Instant;

use super::SystemClock;

impl SystemClock {
    /// A clock whose `now` counts from this call.
    pub(crate) fn new() -> Self {
        Self { start: Instant::now() }
    }
}
