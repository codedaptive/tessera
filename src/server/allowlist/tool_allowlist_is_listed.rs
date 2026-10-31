//! `ToolAllowlist::is_listed`.

use super::{short_tool_name, ToolAllowlist, DEFAULT_MCP_TOOLS};

impl ToolAllowlist {
    /// Whether `tools/list` shows the tool named `name`: the allowlist names it, or, with no allowlist, it is on
    /// the default surface. An allowlist replaces the default surface entirely, so it can list any tool.
    pub fn is_listed(&self, name: &str) -> bool {
        let short = short_tool_name(name);
        match &self.names {
            Some(names) => names.iter().any(|n| n == short),
            None => DEFAULT_MCP_TOOLS.contains(&short),
        }
    }
}
