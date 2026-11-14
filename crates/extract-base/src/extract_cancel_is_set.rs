//! `ExtractCancel::is_set`: whether the extraction should stop.

use crate::ExtractCancel;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl ExtractCancel {
    /// True once `set` was called on this token or a clone, or once its deadline has passed. The flag is read
    /// first, so a token without a deadline never reads the clock.
    pub fn is_set(&self) -> bool {
        self.flag.load(Ordering::Relaxed)
            || self.deadline.is_some_and(|deadline| Instant::now() >= deadline)
    }
}
