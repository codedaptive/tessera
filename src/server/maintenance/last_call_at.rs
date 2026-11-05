//! `LastCall::at`: read the latest client activity.

use super::LastCall;
use std::sync::atomic::Ordering;

impl LastCall {
    pub fn at(&self) -> u64 {
        self.at_ms.load(Ordering::Relaxed)
    }
}
