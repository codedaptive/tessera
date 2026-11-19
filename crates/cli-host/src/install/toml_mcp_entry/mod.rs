//! The `codegraph` MCP entry in Codex's `config.toml`: detect, add and remove it as exact text edits (rule 5), so
//! every other line of the user's file stays as it was; a final line without a newline gets one.

mod add_toml_mcp_entry;
mod command_line;
mod entry_path;
mod has_toml_codegraph_entry;
mod header;
mod key_line;
mod key_path;
mod line_kind;
mod line_kinds;
mod remove_toml_mcp_entry;
mod table_header;
mod value_lines;
pub use add_toml_mcp_entry::add_toml_mcp_entry;
pub use has_toml_codegraph_entry::has_toml_codegraph_entry;
pub use remove_toml_mcp_entry::remove_toml_mcp_entry;
#[cfg(test)]
mod add_toml_mcp_entry_tests;
#[cfg(test)]
mod command_line_tests;
#[cfg(test)]
mod has_toml_codegraph_entry_tests;
#[cfg(test)]
mod key_line_tests;
#[cfg(test)]
mod key_path_tests;
#[cfg(test)]
mod line_kinds_tests;
#[cfg(test)]
mod remove_toml_mcp_entry_tests;
#[cfg(test)]
mod table_header_tests;
#[cfg(test)]
mod value_lines_tests;
