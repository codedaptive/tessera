//! A raw `CODEGRAPH_MCP_TOOLS` value read into short tool names.

use super::short_tool_name;

/// The short names in `raw`: split on commas, each trimmed and stripped of one leading `codegraph_`, empty
/// entries dropped. None when nothing is left (an empty or blank value, `,`, a bare `codegraph_`): no allowlist.
/// The fork's `parseToolAllowlist`.
pub fn parse_tool_allowlist(raw: &str) -> Option<Vec<String>> {
    let names: Vec<String> = raw
        .split(',')
        .map(|entry| short_tool_name(entry.trim()).to_string())
        .filter(|name| !name.is_empty())
        .collect();
    (!names.is_empty()).then_some(names)
}
