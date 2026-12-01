//! `HttpSessionEntry`.

use crate::protocol::Session;
use std::sync::Arc;
use std::time::Instant;

/// One live session and when it was last used.
pub(super) struct HttpSessionEntry {
    pub(super) session: Arc<Session>,
    pub(super) last_use: Instant,
}
