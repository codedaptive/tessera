//! The environment variable that holds a launcher's tool allowlist.

/// `CODEGRAPH_MCP_TOOLS`: comma-separated tool names (`explore,node` or `codegraph_explore,codegraph_node`). The
/// fork's name, so a host configuration written for CodeGraph trims Tessera's surface the same way.
pub const MCP_TOOLS_ENV: &str = "CODEGRAPH_MCP_TOOLS";
