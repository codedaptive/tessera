//! `SessionCall::with_savings`.

use super::SessionCall;
use crate::savings::SavingsSession;

impl<'a> SessionCall<'a> {
    /// The same session context, now lending `savings` to the tool.
    pub fn with_savings(self, savings: &'a dyn SavingsSession) -> SessionCall<'a> {
        SessionCall { savings: Some(savings), ..self }
    }
}
