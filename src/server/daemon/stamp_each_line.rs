//! Session input that stamps shared client activity when it hands out bytes.

use crate::server::maintenance::{LastCall, MaintenanceClock};
use std::sync::Arc;

/// Stamps nonempty buffered reads so already-buffered client input also counts as activity.
pub(super) struct StampEachLine<R> {
    pub(super) inner: R,
    pub(super) last_call: Arc<LastCall>,
    pub(super) clock: MaintenanceClock,
}
