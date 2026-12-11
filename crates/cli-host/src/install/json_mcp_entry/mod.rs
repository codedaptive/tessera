//! The `ccting` MCP entry in a JSON config's `mcpServers` (Claude's and Cursor's): detect, add (stdio or HTTP) and
//! remove it. Key order is kept because the workspace builds serde_json with `preserve_order`.

mod add_json_http_entry;
mod add_json_mcp_entry;
mod has_json_ccting_entry;
mod name;
mod remove_json_mcp_entry;
mod servers;
pub use add_json_http_entry::add_json_http_entry;
pub use add_json_mcp_entry::add_json_mcp_entry;
pub use has_json_ccting_entry::has_json_ccting_entry;
pub(crate) use name::NAME;
pub use remove_json_mcp_entry::remove_json_mcp_entry;
#[cfg(test)]
mod add_json_http_entry_tests;
#[cfg(test)]
mod add_json_mcp_entry_tests;
#[cfg(test)]
mod has_json_ccting_entry_tests;
#[cfg(test)]
mod remove_json_mcp_entry_tests;
