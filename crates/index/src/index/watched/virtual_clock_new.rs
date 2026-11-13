//! `VirtualClock::new`: a virtual clock at zero.

use std::sync::Mutex;
use std::time::Duration;

use super::VirtualClock;

impl VirtualClock {
    /// A clock reading zero.
    pub(crate) fn new() -> Self {
        Self { now: Mutex::new(Duration::ZERO) }
    }
}
