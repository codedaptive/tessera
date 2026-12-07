//! `NodeTool`: the server's `codegraph_node` tool.
//! No sibling test: it is a data holder whose `Tool` methods need a real indexed project. The node rows of
//! crates/tessera/tests/tools/tool_stale_catch_up.rs prove it.

use ::tool_support::registry::ProjectTool;

/// Serves `codegraph_node` through project admission. A session call lends the session's fresh-sync handle so a
/// stale file is caught up before the answer (`handle_node_in_session`; server spec rules 36 and 55); a bare call has
/// none and answers stale (`project.answer`).
pub struct NodeTool {
    pub project: ProjectTool,
}
