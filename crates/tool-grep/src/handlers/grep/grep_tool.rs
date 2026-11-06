use ::tool_support::registry::ProjectTool;

/// Serves grep-mcp.ts `handleGrepTool` through project admission and its nearest-index root rule.
pub struct GrepTool {
    pub project: ProjectTool,
}
