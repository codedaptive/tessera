//! `Session::with_allowlist`.

use super::Session;
use ::server_core::allowlist::ToolAllowlist;

impl Session {
    /// The session with `allowlist` deciding what `tools/list` shows and which tools it may call
    /// (`ToolAllowlist::told` for a list the client named, `ToolAllowlist::untold` for this process's own).
    pub fn with_allowlist(mut self, allowlist: ToolAllowlist) -> Session {
        self.allowlist = allowlist;
        self
    }
}
