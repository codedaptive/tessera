//! Whether `tools/list` names one spec tool.

/// True when `listed` names `mcp_name` (`symbol`) or, as the pre-0.2.0 bridge, `codegraph_<mcp_name>`: a Ting
/// before 0.2.0 lists each tool with the prefix.
pub fn tool_listed(listed: &[String], mcp_name: &str) -> bool {
    listed
        .iter()
        .any(|name| name == mcp_name || name.strip_prefix("codegraph_") == Some(mcp_name))
}
