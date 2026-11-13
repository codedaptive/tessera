//! `ExtractCancel::new`: a fresh token nobody has set.

use crate::ExtractCancel;

impl ExtractCancel {
    /// An unset token with no deadline.
    pub fn new() -> Self {
        Self::default()
    }
}
