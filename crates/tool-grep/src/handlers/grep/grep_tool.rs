use ::tool_support::registry::ProjectTool;

/// Serves grep-mcp.ts `handleGrepTool` through project admission and its nearest-index root rule.
pub(crate) struct GrepTool {
    pub project: ProjectTool,
}
