//! `StampEachReply::new`.

use super::stamp_each_reply::StampEachReply;
use crate::server::maintenance::{LastCall, MaintenanceClock};
use std::sync::Arc;

impl<W> StampEachReply<W> {
    pub(super) fn new(inner: W, last_call: Arc<LastCall>, clock: MaintenanceClock) -> Self {
        Self {
            inner,
            last_call,
            clock,
        }
    }
}
