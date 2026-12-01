//! The live HTTP sessions of one machine server.

use super::http_session_entry::HttpSessionEntry;
use std::collections::HashMap;
use std::sync::Mutex;

/// The live HTTP sessions by `Mcp-Session-Id`, each with when a request last used it. A session lives until a
/// DELETE ends it (`end`), until `HTTP_SESSION_IDLE` passes with no request for it, or until it is the least
/// recently used when `MAX_HTTP_SESSIONS` are live and one more is opened. `find` and `open` take the time as
/// `now` so the caller's clock decides expiry.
#[derive(Default)]
pub struct HttpSessions {
    pub(super) live: Mutex<HashMap<String, HttpSessionEntry>>,
}
