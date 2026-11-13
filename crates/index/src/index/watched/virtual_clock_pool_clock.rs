//! `VirtualClock` as a `PoolClock`.

use std::sync::PoisonError;
use std::time::Duration;

use super::{PoolClock, VirtualClock};

impl PoolClock for VirtualClock {
    fn now(&self) -> Duration {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Always: the clock moves forward by `d` in place of the wait.
    fn skip(&self, d: Duration) -> bool {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) += d;
        true
    }
}
