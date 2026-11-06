//! `ToolAllowlist::is_callable`.

use super::{short_tool_name, ToolAllowlist};

impl ToolAllowlist {
    /// Whether a call of the tool named `name` may run. Not `is_listed`: with no allowlist every registered tool
    /// may be called, listed or not; with one, only the tools it names (a client that cached an older list is
    /// refused too).
    pub fn is_callable(&self, name: &str) -> bool {
        let short = short_tool_name(name);
        match &self.names {
            Some(names) => names.iter().any(|n| n == short),
            None => true,
        }
    }
}
