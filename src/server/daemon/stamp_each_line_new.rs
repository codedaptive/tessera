//! `StampEachLine::new`.

use super::stamp_each_line::StampEachLine;
use crate::server::maintenance::{LastCall, MaintenanceClock};
use std::sync::Arc;

impl<R> StampEachLine<R> {
    /// Wraps input with the shared activity timestamp and clock.
    pub(super) fn new(inner: R, last_call: Arc<LastCall>, clock: MaintenanceClock) -> Self {
        Self {
            inner,
            last_call,
            clock,
        }
    }
}
