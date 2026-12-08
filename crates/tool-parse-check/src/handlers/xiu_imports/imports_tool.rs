//! `ImportsTool`: the server's `codegraph_imports` tool (Xiu's C2).
//!
//! A plain struct, so it has no test; its `Tool` methods are in imports_tool_call.rs.

use ::tool_support::registry::ProjectTool;

/// Serves `answer_imports` through project admission. A session call lends the session's fresh-sync handle so a
/// stale file is caught up before the answer (server spec rules 36 and 63); a bare call has none.
pub struct ImportsTool {
    pub project: ProjectTool,
}
