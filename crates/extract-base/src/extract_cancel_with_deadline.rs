//! `ExtractCancel::with_deadline`: a token that sets itself when a moment passes.

use crate::ExtractCancel;
use std::time::Instant;

impl ExtractCancel {
    /// An unset token that reads as set from `deadline` on.
    pub fn with_deadline(deadline: Instant) -> Self {
        Self {
            deadline: Some(deadline),
            ..Self::default()
        }
    }
}
