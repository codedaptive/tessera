//! The tool allowlist (`CODEGRAPH_MCP_TOOLS`): which tools `tools/list` shows a session and which it may call.
//! The server owns the listing policy; the tools themselves are the tools lane's (`protocol::Tool`).

mod default_mcp_tools;
mod mcp_tools_env;
mod parse_tool_allowlist;
mod short_tool_name;
mod tool_allowlist;
mod tool_allowlist_is_callable;
mod tool_allowlist_is_listed;
mod tool_allowlist_refusal;
mod tool_allowlist_told;
mod tool_allowlist_untold;

pub use default_mcp_tools::DEFAULT_MCP_TOOLS;
pub use mcp_tools_env::MCP_TOOLS_ENV;
pub use parse_tool_allowlist::parse_tool_allowlist;
pub use short_tool_name::short_tool_name;
pub use tool_allowlist::ToolAllowlist;

#[cfg(test)]
mod default_mcp_tools_tests;
#[cfg(test)]
mod mcp_tools_env_tests;
#[cfg(test)]
mod parse_tool_allowlist_tests;
#[cfg(test)]
mod short_tool_name_tests;
#[cfg(test)]
mod tool_allowlist_is_callable_tests;
#[cfg(test)]
mod tool_allowlist_is_listed_tests;
#[cfg(test)]
mod tool_allowlist_refusal_tests;
#[cfg(test)]
mod tool_allowlist_tests;
#[cfg(test)]
mod tool_allowlist_told_tests;
#[cfg(test)]
mod tool_allowlist_untold_tests;
