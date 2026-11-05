//! `LastCall::new`: begin counting quiet time from server start.

use super::LastCall;
use std::sync::atomic::AtomicU64;

impl LastCall {
    pub fn new(at_ms: u64) -> LastCall {
        LastCall { at_ms: AtomicU64::new(at_ms) }
    }
}
