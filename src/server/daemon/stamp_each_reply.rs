//! Session output that advances shared activity when each reply is flushed.

use crate::server::maintenance::{LastCall, MaintenanceClock};
use std::sync::Arc;

pub(super) struct StampEachReply<W> {
    pub(super) inner: W,
    pub(super) last_call: Arc<LastCall>,
    pub(super) clock: MaintenanceClock,
}
