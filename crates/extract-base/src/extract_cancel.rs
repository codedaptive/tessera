//! `ExtractCancel`: the token that stops one file's extraction.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

/// Stops an extraction that is running. The caller keeps a clone and calls `set` (made for sync's watched pool,
/// which gives up on a file at 3x its budget); clones share one flag. A token with a deadline also reads as set once the deadline
/// passes.
#[derive(Clone, Debug, Default)]
pub struct ExtractCancel {
    pub(crate) flag: Arc<AtomicBool>,
    pub(crate) deadline: Option<Instant>,
}

impl ExtractCancel {
    /// An unset token with no deadline.
    pub fn new() -> Self {
        Self::default()
    }
}
