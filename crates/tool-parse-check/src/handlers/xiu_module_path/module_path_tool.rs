//! `ModulePathTool`: the server's `module_path` tool (Xiu's C1).
//!
//! A plain struct, so it has no test; its `Tool` methods are in module_path_tool_call.rs.

use ::tool_support::registry::ProjectTool;

/// Serves `handle_module_path` through project admission. A session call lends its fresh-sync handle to
/// `answer_module_path`, so a stale file is caught up before it is answered.
pub struct ModulePathTool {
    pub project: ProjectTool,
}
