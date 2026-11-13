//! `SessionCall::with_fresh_sync`.

use super::{FreshSync, SessionCall};

impl<'a> SessionCall<'a> {
    /// The same session context, now lending `fresh_sync` to the tool.
    pub fn with_fresh_sync(self, fresh_sync: &'a dyn FreshSync) -> SessionCall<'a> {
        SessionCall { fresh_sync: Some(fresh_sync), ..self }
    }
}
