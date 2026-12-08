//! Done 11's listing rows: each spec tool shows in `tools/list`.
use super::{judged, XiuVerdict, SPEC_TOOLS};

/// `<ID>-listed` for each of the ten spec tools, in spec order: PASS when `listed` names its MCP name.
pub fn judge_listing(listed: &[String]) -> Vec<XiuVerdict> {
    SPEC_TOOLS
        .iter()
        .map(|tool| {
            let result = if listed.iter().any(|name| name == tool.mcp_name) {
                Ok(format!("{} listed", tool.mcp_name))
            } else {
                Err(format!("{} not in tools/list", tool.mcp_name))
            };
            judged(&format!("{}-listed", tool.row), tool.spec_line, tool.owner, result)
        })
        .collect()
}
