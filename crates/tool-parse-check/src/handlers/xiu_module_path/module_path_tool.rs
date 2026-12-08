//! `ModulePathTool`: the server's `codegraph_module_path` tool (Xiu's C1).
//!
//! A plain struct, so it has no test; its `Tool` methods are in module_path_tool_call.rs.

use ::tool_support::registry::ProjectTool;

/// Serves `handle_module_path` through project admission. A session call lends no fresh-sync handle to the answer:
/// it reads `mod` declarations from disk, not a file's indexed rows.
pub struct ModulePathTool {
    pub project: ProjectTool,
}
