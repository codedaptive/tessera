//! `HttpSessions::end`.

use super::HttpSessions;
use crate::daemon::lock_ignoring_poison;

impl HttpSessions {
    /// Ends session `id` (a client's DELETE); false when no live session has that id. A request already being
    /// answered for it finishes, since it holds its own reference.
    pub fn end(&self, id: &str) -> bool {
        lock_ignoring_poison(&self.live).remove(id).is_some()
    }
}
