//! The MCP protocol of one session: JSON-RPC 2.0 lines in, answers out (`initialize`, `tools/list`,
//! `tools/call`, `codegraph/releaseProject` and the probes), and the tool registry the tools lane plugs its tools into through `Tool`.

mod building_note;
mod error_code;
mod error_reply;
pub mod insert_bounded;
mod needs_builder_ensure;
mod seed_worktree_index;
mod unbuilt_directory_note;
mod unseeded_worktree_note;
mod protocol_version;
mod result_reply;
mod serve_lines;
mod server_info;
mod session;
mod session_call;
mod session_dispatch;
mod session_handle_line;
mod session_new;
mod session_release_project;
mod session_shared;
mod session_tools_call;
mod session_with_allowlist;
mod tool;
mod tool_call;
mod tool_content;
mod tool_registry;
mod tool_registry_default;
mod tool_registry_definitions;
mod tool_registry_get;
mod tool_registry_listed_definitions;
mod tool_registry_new;
mod tool_registry_register;
mod tool_result;
mod tool_result_text;

pub use error_code::ErrorCode;
pub use protocol_version::PROTOCOL_VERSION;
pub use serve_lines::serve_lines;
pub use server_info::server_info;
pub use session::Session;
pub use session_call::SessionCall;
pub use tool::Tool;
pub use tool_call::ToolCall;
pub use tool_content::ToolContent;
pub use tool_registry::ToolRegistry;
pub use tool_result::ToolResult;

use error_reply::error_reply;
use result_reply::result_reply;

#[cfg(test)]
mod fake_tool;

#[cfg(test)]
mod building_note_tests;
#[cfg(test)]
mod needs_builder_ensure_tests;
#[cfg(test)]
mod seed_worktree_index_tests;
#[cfg(test)]
mod unbuilt_directory_note_tests;
#[cfg(test)]
mod unseeded_worktree_note_tests;
#[cfg(test)]
mod error_code_tests;
#[cfg(test)]
mod error_reply_tests;
#[cfg(test)]
mod protocol_version_tests;
#[cfg(test)]
mod result_reply_tests;
#[cfg(test)]
mod serve_lines_tests;
#[cfg(test)]
mod server_info_tests;
#[cfg(test)]
mod session_call_tests;
#[cfg(test)]
mod session_dispatch_tests;
#[cfg(test)]
mod session_handle_line_tests;
#[cfg(test)]
mod session_new_tests;
#[cfg(test)]
mod session_release_project_tests;
#[cfg(test)]
mod session_shared_tests;
#[cfg(test)]
mod session_tests;
#[cfg(test)]
mod session_tools_call_tests;
#[cfg(test)]
mod insert_bounded_tests;
#[cfg(test)]
mod session_builder_bounded_tests;
#[cfg(test)]
mod session_builder_gate_tests;
#[cfg(test)]
mod session_builder_guidance_tests;
#[cfg(test)]
mod session_builder_support_tests;
#[cfg(test)]
mod session_with_allowlist_tests;
#[cfg(test)]
mod tool_call_tests;
#[cfg(test)]
mod tool_content_tests;
#[cfg(test)]
mod tool_registry_default_tests;
#[cfg(test)]
mod tool_registry_definitions_tests;
#[cfg(test)]
mod tool_registry_get_tests;
#[cfg(test)]
mod tool_registry_listed_definitions_tests;
#[cfg(test)]
mod tool_registry_new_tests;
#[cfg(test)]
mod tool_registry_register_tests;
#[cfg(test)]
mod tool_registry_tests;
#[cfg(test)]
mod tool_result_tests;
#[cfg(test)]
mod tool_result_text_tests;
#[cfg(test)]
mod tool_tests;
