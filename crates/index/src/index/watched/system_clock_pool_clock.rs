//! `SystemClock` as a `PoolClock`.

use std::time::Duration;

use super::{PoolClock, SystemClock};

impl PoolClock for SystemClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }

    /// Never: the pool waits for real.
    fn skip(&self, _d: Duration) -> bool {
        false
    }
}
