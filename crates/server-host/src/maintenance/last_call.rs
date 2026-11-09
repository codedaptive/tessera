//! The latest client activity shared by every connection and the maintenance timer.

use std::sync::atomic::AtomicU64;

/// A forward-only epoch-millisecond timestamp; a wall-clock reversal cannot erase activity.
pub struct LastCall {
    pub(super) at_ms: AtomicU64,
}
