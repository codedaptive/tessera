//! `LastCall::touch`: retain the most recent client activity across connections.

use super::LastCall;
use std::sync::atomic::Ordering;

impl LastCall {
    pub fn touch(&self, at_ms: u64) {
        self.at_ms.fetch_max(at_ms, Ordering::Relaxed);
    }
}
