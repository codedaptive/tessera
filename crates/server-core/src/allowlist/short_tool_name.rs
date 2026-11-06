//! The short spelling of a tool name.

/// `name` without one leading `codegraph_`: the spelling the allowlist compares, so `node` and
/// `codegraph_node` name the same tool, and an extension tool without the prefix is named as it is.
pub fn short_tool_name(name: &str) -> &str {
    name.strip_prefix("codegraph_").unwrap_or(name)
}
